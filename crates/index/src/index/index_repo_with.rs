//! `index_repo_with`: `index_repo` with its extraction, budget and clock given.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use super::elapsed_ms::elapsed_ms;
use super::flush_bundles::flush_bundles;
use super::index_pool_events::IndexPoolEvents;
use super::index_seams::IndexSeams;
use super::new_index_result::new_index_result;
use super::now_ms::now_ms;
use super::pool_shape::pool_shape;
use super::resolve_step::resolve_step;
use super::scan_index_paths::scan_index_paths;
use super::summarize_scan_skips::summarize_scan_skips;
use super::synthesis_step::synthesis_step;
use super::with_cancel_mirror::with_cancel_mirror;
use super::{
    detect_framework_names, frameworks_named, index_state_value, run_watched_pool, stamp_indexed_frameworks,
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
use crate::rebuild_search;
use ::search::SearchSink;

/// `index_repo`, extracting each file with `seams.extract`, giving it `seams.budget`, and running the extraction pool
/// on `seams.clock`; `index_repo` passes `IndexSeams::default()`. Every file gets the run's one cancel token, set
/// from `cancel` while the pool runs (`with_cancel_mirror`). Sets `INDEX_STATE_KEY` to "indexing" before discovery
/// (on a store with no nodes, clearing the segment vocabulary beside it) and, when the run succeeded, prunes an
/// existing store's vocabulary before the search rebuild and stamps the module-config snapshot
/// (`stamp_module_config_snapshot`) and the frameworks (`stamp_indexed_frameworks`) before finishing the git state;
/// all of these writes are advisory.
pub(crate) fn index_repo_with(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
    seams: IndexSeams,
) -> Result<IndexResult, StoreError> {
    let started = Instant::now();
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
    let frameworks = detect_framework_names(root, &paths);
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
    result.resolution = resolve_step(store, root, options, &mut result, progress);
    synthesis_step(
        &mut result,
        progress,
        || synthesize_store(store, &StoreContext::new(store, root)),
        || store.set_metadata(SYNTHESIS_PENDING_KEY, "0", indexed_at),
        || store.counts().map(|counts| counts.edges),
    );
    result.success = !result.cancelled && !matches!(result.resolution, ResolutionOutcome::Failed { .. });
    // Pruned before the rebuild so the sidecar's stamp is the revision the prune leaves (fork :858-865).
    let _ = (!fresh && result.success).then(|| store.prune_name_segment_vocab());
    result.warnings.extend(rebuild_search(store, search));
    if result.success {
        stamp_module_config_snapshot(store, root, indexed_at);
        stamp_frameworks(store, root, &frameworks, indexed_at);
    }
    if let (Some((git, snapshot)), true) = (&git_state, result.success) {
        finish_git_index_state(store, *git, root, snapshot, true, &[], indexed_at)?;
    }
    result.timings.total_ms = elapsed_ms(started.elapsed());
    Ok(result)
}

/// A successful run's framework stamp (fork `src/index.ts`:901): `frameworks` extracted every file, and the resolver
/// set is what detection finds over the files the store now holds, the set `read_index_status_facts` compares it
/// with. Advisory like the fork's: a failed read skips the stamp and a failed write is dropped.
fn stamp_frameworks(store: &Store, root: &Path, frameworks: &[String], indexed_at: i64) {
    let Ok(files) = store.all_files() else { return };
    let paths: Vec<String> = files.into_iter().map(|file| file.path).collect();
    stamp_indexed_frameworks(frameworks, &detect_framework_names(root, &paths), &mut |key, value| {
        let _ = store.set_metadata(key, value, indexed_at);
    });
}
