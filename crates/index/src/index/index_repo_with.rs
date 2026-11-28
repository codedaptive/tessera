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
use super::new_index_result::new_index_result;
use super::now_ms::now_ms;
use super::pool_shape::pool_shape;
use super::rebuild_search_beside::rebuild_search_beside;
use super::resolve_step::resolve_step;
use super::scan_index_paths::scan_index_paths;
use super::stamp_frameworks::stamp_frameworks;
use super::summarize_scan_skips::summarize_scan_skips;
use super::synthesis_step::synthesis_step;
use super::with_cancel_mirror::with_cancel_mirror;
use super::{
    frameworks_named, index_state_value, run_watched_pool,
    stamp_module_config_snapshot, write_bundles, FileBundle, IndexOptions, IndexProgress, IndexResult,
    ResolutionOutcome,
};
use crate::{IndexState, INDEX_STATE_KEY};
use ::extract_base::ExtractCancel;
use ::resolve::synthesis::{synthesize_store, SYNTHESIS_PENDING_KEY};
use ::resolve_base::store_context::StoreContext;
use ::source_files::ScanSkipStats;
use ::store::Store;
use ::store::StoreError;
use crate::begin_git_index_state;
use crate::finish_git_index_state;
use ::search::SearchSink;

/// `index_repo`, extracting each file with `seams.extract`, giving it `seams.budget`, and running the extraction pool
/// on `seams.clock`; `index_repo` passes `IndexSeams::default()`. Every file gets the run's one cancel token, set
/// from `cancel` while the pool runs (`with_cancel_mirror`). Sets `INDEX_STATE_KEY` to "indexing" before discovery
/// (on a store with no nodes, clearing the segment vocabulary beside it). The search rebuild runs beside resolution,
/// synthesis and, when the run succeeded, the prune of an existing store's vocabulary, on a second store reader
/// (`rebuild_search_beside`; with no second reader it runs after them instead); it is joined after them, pulsing
/// `progress` with the phase last reported from the files it reads and the sidecar's progress, and stamped. A
/// successful run then stamps the module-config snapshot (`stamp_module_config_snapshot`) and the frameworks
/// (`stamp_indexed_frameworks`) before finishing the git state; all of these writes are advisory.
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
    let git_state = match options.git {
        Some(git) => Some((
            git,
            begin_git_index_state(store, git, root, true, indexed_at)?,
        )),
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
    // The sidecar rebuild runs beside resolution, synthesis and the prune, on a second reader; at the join it pulses
    // progress from the files it reads and the sidecar's progress, and it is stamped after the prune, so the stamp is
    // the revision the prune leaves (fork :858-865).
    let ((), warning) = rebuild_search_beside(store, search, progress, &phase, |progress| {
        link_and_prune(store, root, options, fresh, indexed_at, &mut result, progress)
    });
    result.warnings.extend(warning);
    if result.success {
        stamp_module_config_snapshot(store, root, indexed_at);
        stamp_frameworks(store, root, &paths, &frameworks, &markers, indexed_at);
    }
    if let (Some((git, snapshot)), true) = (&git_state, result.success) {
        finish_git_index_state(store, *git, root, snapshot, true, &[], indexed_at)?;
    }
    result.timings.total_ms = elapsed_ms(started.elapsed());
    Ok(result)
}

/// The build's work after the writes, in order: resolution (`resolve_step`, inside the store's bulk index window,
/// `Store::with_bulk_index_window`, when it will run), synthesis (`synthesis_step`, after it, outside the window), the
/// result's `success`, and, when it succeeded over an existing graph (`fresh` false), the vocabulary prune. It runs
/// beside the sidecar rebuild (`rebuild_search_beside`); the prune is last, so the stamp taken after it is the revision
/// the prune leaves. A failed prune is ignored.
fn link_and_prune(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    fresh: bool,
    indexed_at: i64,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) {
    // Only resolve_step is inside the window: synthesis reads edges by target (edges_in), and the window drops
    // idx_edges_target_kind. The window's seven dropped indexes are rebuilt once after the resolve's writes instead
    // of maintained per row. The guard copies resolve_scoped_step.rs:45, so a resolve that would return NotRun opens
    // no window. A Kit failure is never hidden: a failed drop means the resolve never runs and resolution is Failed;
    // a failed recreate after the resolve committed is Failed too, and the next `open_writer` recreates the indexes.
    result.resolution = if !result.cancelled && options.resolve {
        store
            .with_bulk_index_window(|store| Ok(resolve_step(store, root, options, result, progress)))
            .unwrap_or_else(|e| ResolutionOutcome::Failed { error: e.to_string() })
    } else {
        resolve_step(store, root, options, result, progress)
    };
    synthesis_step(
        result,
        progress,
        || synthesize_store(store, &StoreContext::new(store, root)),
        || store.set_metadata(SYNTHESIS_PENDING_KEY, "0", indexed_at),
        || store.counts().map(|counts| counts.edges),
    );
    result.success = !result.cancelled && !matches!(result.resolution, ResolutionOutcome::Failed { .. });
    let _ = (!fresh && result.success).then(|| store.prune_name_segment_vocab());
}
