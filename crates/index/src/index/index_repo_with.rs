//! `index_repo_with`: `index_repo` with its extraction, budget and clock given.

use std::cell::Cell;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use super::detect_framework_names_stamped::detect_framework_names_stamped;
use super::elapsed_ms::elapsed_ms;
use super::flush_bundles::flush_bundles;
use super::index_pool_events::IndexPoolEvents;
use super::index_seams::IndexSeams;
use super::link_and_prune::link_and_prune;
use super::new_index_result::new_index_result;
use super::not_indexed_pairs::not_indexed_pairs;
use super::now_ms::now_ms;
use super::pool_shape::pool_shape;
use super::rebuild_search_beside::rebuild_search_beside;
use super::scan_index_paths::scan_index_paths;
use super::finish_index_build::finish_index_build;
use super::summarize_scan_skips::summarize_scan_skips;
use super::with_cancel_mirror::with_cancel_mirror;
use super::{
    frameworks_named, index_state_value, run_watched_pool, stamp_index_state, write_bundles, FileBundle, IndexOptions,
    IndexProgress, IndexResult,
};
use crate::{IndexState, INDEX_STATE_KEY};
use ::extract_base::ExtractCancel;
use ::source_files::ScanSkipStats;
use ::store::Store;
use ::store::StoreError;
use crate::begin_git_index_state;
use crate::clear_git_index_state;
use ::search::SearchSink;

/// `index_repo`, extracting each file with `seams.extract`, giving it `seams.budget`, and running the extraction pool
/// on `seams.clock`; `index_repo` passes `IndexSeams::default()`. Every file gets the run's one cancel token, set
/// from `cancel` while the pool runs (`with_cancel_mirror`). Sets `INDEX_STATE_KEY` to "indexing" before discovery
/// (on a store with no nodes, clearing the segment vocabulary beside it). The search rebuild runs beside resolution,
/// synthesis and, when the run succeeded, the prune of an existing store's vocabulary, on a scoped thread
/// (`rebuild_search_beside`); it reads the nodes first, pulsing `progress` per file read, and is joined after them,
/// pulsing `progress` with the sidecar's progress, and stamped with `Store::content_revision`; a sidecar that fails
/// to rebuild or stamp is a warning in the result. Then a successful run finishes its job (`finish_index_build`: the
/// module-config snapshot, the frameworks, the git state, the discovery walk's counts of code and data files passed
/// over and of ignored paths (`not_indexed_pairs`), the build stamp and `INDEX_STATE_KEY` in one
/// `Store::finish_index_job_removing` that also removes the retired ignored-path count), so the incomplete mark clears
/// only after the search index is stamped, and the finish, writing metadata and no content rows, leaves the content
/// revision the stamp holds; the finish's error is returned.
/// A run that did not succeed does not finish (an incomplete mark its caller set stays)
/// and writes only `INDEX_STATE_KEY` (`stamp_index_state`), advisory, with `Store::set_metadata`.
pub(crate) fn index_repo_with(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut (dyn SearchSink + Send),
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
    seams: IndexSeams,
) -> Result<IndexResult, StoreError> {
    let started = Instant::now();
    // Every report goes through here, so the phase last shown is known when the sidecar rebuild pulses at its join.
    let phase = Cell::new(None);
    let mut reported = |report: &IndexProgress| {
        phase.set(Some(report.phase));
        progress(report)
    };
    let progress: &mut dyn FnMut(&IndexProgress) = &mut reported;
    let cancelled = || cancel.is_some_and(|flag| flag.load(Ordering::SeqCst));
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    // Fresh as the fork's `freshDb` (:681); a failed read, where the fork throws, counts as not fresh here.
    let fresh = store.counts().is_ok_and(|counts| counts.nodes == 0);
    // The cold build runs under its caller's incomplete mark, so a stored commit is cleared at once.
    let git_state = match options.git {
        Some(git) => {
            let snapshot = begin_git_index_state(store, git, root, true, false, indexed_at)?;
            if snapshot.clear {
                clear_git_index_state(store, indexed_at)?;
            }
            Some((git, snapshot))
        }
        None => None,
    };
    // Marked in flight before the extraction writes, so a run killed mid-way leaves "indexing" behind; advisory, so a
    // failed write is dropped (fork `src/index.ts`:709-713). A fresh store starts its vocabulary empty (:715-722).
    let _ = store.set_metadata(INDEX_STATE_KEY, index_state_value(IndexState::Indexing), indexed_at);
    let _ = fresh.then(|| store.clear_name_segment_vocab());
    let scan = options.scan.clone().unwrap_or_default();
    let mut stats = ScanSkipStats::default();
    let mut paths = scan_index_paths(root, &scan, progress, &mut stats);
    paths.sort();
    let (frameworks, markers) = detect_framework_names_stamped(root, &paths);
    let total = paths.len();
    let mut result = new_index_result(total, elapsed_ms(started.elapsed()));
    // Omit the fork's discovery summary if cancellation is already requested; this snapshot controls metadata
    // only, not stopping: the pool still hands over its first file, if any, before checking cancellation.
    if !cancelled() {
        (result.files_skipped_unsupported, result.top_unsupported_extensions) =
            summarize_scan_skips(&stats);
    }
    let (threads, window) = pool_shape(options);
    let paths = Arc::new(paths);
    let token = ExtractCancel::new();
    let work = Arc::new({
        let (root, paths, overrides) = (root.to_path_buf(), Arc::clone(&paths), scan.overrides.clone());
        let (extract, token, frameworks) = (Arc::clone(&seams.extract), token.clone(), frameworks.clone());
        move |i: usize| {
            let began = Instant::now();
            let bundle = extract(&root, &paths[i], &overrides, indexed_at, &frameworks_named(&frameworks), &token);
            (bundle, began.elapsed())
        }
    });
    let mut write = |bundles: &[FileBundle]| write_bundles(store, bundles);
    let mut events = IndexPoolEvents {
        root,
        paths: &paths,
        overrides: &scan.overrides,
        budget: &*seams.budget,
        indexed_at,
        per_batch: options.files_per_batch.max(1),
        result: &mut result,
        buffer: Vec::new(),
        written: 0,
        failure: None,
        write: &mut write,
        progress: &mut *progress,
        cancelled: &cancelled,
        handed: 0,
    };
    with_cancel_mirror(cancel, &token, || run_watched_pool(total, threads, window, work, seams.clock, &mut events));
    let IndexPoolEvents { mut buffer, mut written, failure, .. } = events;
    if let Some(err) = failure {
        return Err(err);
    }
    flush_bundles(&mut buffer, &mut write, &mut result, &mut written, progress)?;
    result.cancelled = cancelled();
    // The sidecar rebuild runs beside resolution, synthesis and the prune, on a scoped thread from nodes read first;
    // at the join it pulses progress from the sidecar's progress, and it is stamped before the finish, so no reader
    // sees a finished index whose search index is not yet built (server spec rule 56).
    let ((), warning) = rebuild_search_beside(store, search, progress, &phase, |progress| {
        link_and_prune(store, root, options, fresh, indexed_at, &mut result, progress)
    });
    result.warnings.extend(warning);
    if result.success {
        let git = git_state.as_ref().map(|(git, snapshot)| (*git, snapshot));
        let digest = options.scope_digest.as_deref();
        let not_indexed = &not_indexed_pairs(&stats);
        finish_index_build(store, root, git, digest, &paths, &frameworks, &markers, &result, not_indexed, indexed_at)?;
    } else {
        // Advisory like the fork's end-of-index reconcile (`src/index.ts`:915-944), so a failed write is dropped.
        stamp_index_state(&result, &mut |key, value| {
            let _ = store.set_metadata(key, value, indexed_at);
        });
    }
    result.timings.total_ms = elapsed_ms(started.elapsed());
    Ok(result)
}
