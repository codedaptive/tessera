//! `index_repo`: the cold build of one repository root into the store.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use super::elapsed_ms::elapsed_ms;
use super::flush_bundles::flush_bundles;
use super::index_pool_events::IndexPoolEvents;
use super::new_index_result::new_index_result;
use super::now_ms::now_ms;
use super::pool_shape::pool_shape;
use super::resolve_step::resolve_step;
use super::scan_index_paths::scan_index_paths;
use super::summarize_scan_skips::summarize_scan_skips;
use super::synthesis_step::synthesis_step;
use super::{
    detect_framework_names, extract_one, frameworks_named, run_watched_pool, write_bundles, FileBundle,
    IndexOptions, IndexProgress, IndexResult, ResolutionOutcome,
};
use ::resolve::synthesis::{synthesize_store, SYNTHESIS_PENDING_KEY};
use ::resolve_base::store_context::StoreContext;
use ::source_files::ScanSkipStats;
use ::store::Store;
use ::store::StoreError;
use crate::begin_git_index_state;
use crate::finish_git_index_state;
use crate::rebuild_search;
use ::search::SearchSink;

/// The fork's `indexAll`: discovers the in-scope files under `root`, sorts them, and detects frameworks once
/// before extraction (`4fdda779`, `src/extraction/index.ts`:2505-2515). Each worker rebuilds its resolvers from
/// those names (`index.ts`:2618-2622), extracts with `extract_one`, and hands the bundles over through
/// the store's writer in sorted path order, `files_per_batch` files per transaction, while later files are still
/// being extracted (`run_watched_pool`). Each file has the fork's parse budget from when a worker takes it,
/// `parse_budget` of its size on disk in bytes where the fork counts the JS string length (10 s, plus 10 s per whole
/// 100,000, at most 20 s: `src/extraction/parse-pool.ts`:73-75, 140-143), or of 0 bytes when it cannot be read. A
/// file with no result after `ABANDON_MULTIPLIER` (3, parse-pool.ts:87) budgets is not waited for: it is recorded
/// with its text, no nodes and a `parse_error` "Parse timed out after Nms" (`timed_out_bundle`) and counted errored,
/// and its worker's late result is dropped (fork `onHardTimeout` and `recordParseFailure`,
/// `src/extraction/parse-pool.ts`:507-520, `index.ts`:2725-2738). The fork's retry pass for timed-out files is not
/// run. Then, unless `options.resolve` is off, resolves the stored references over the store
/// (`resolve_step`) and, when resolution ran, synthesizes callback edges over the resolved graph
/// (`synthesize_store`, `synthesis_step`), setting `SYNTHESIS_PENDING_KEY` to `"0"` when that succeeded. `store` is
/// expected empty (a cold build deletes no row it did not write: resolution deletes only the reference rows it
/// resolved). `progress` is called on this thread: initially and per accepted file in discovery's loop, per file
/// handed over, per file that finished while an earlier one is still awaited, once for a file past its budget, per
/// batch written, and before and after resolution. `cancel` stops after the file being handed over:
/// what was written stays written, resolution does not run, and the result says `cancelled`. An absent scan uses
/// zero-config settings here; only project entry points load `codegraph.json`.
///
/// Around the writes: with `options.git`, the git state is begun before discovery and, when the build succeeded,
/// finished (`begin_git_index_state`, `finish_git_index_state`, as a full write). After them, cancelled or not,
/// `search` is rebuilt from every node the store then holds; a sidecar failure is a warning in the result.
///
/// Errors: a store write during extraction that fails ends the build with that error; a file's own failure never
/// does. A store error during resolution does not: the extraction's rows stand, the result's `resolution` is
/// `ResolutionOutcome::Failed` and `success` is false. A synthesis failure, or a failure to clear the pending flag
/// after it, is a warning in the result, never an error or `success = false`.
pub fn index_repo(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<IndexResult, StoreError> {
    let started = Instant::now();
    let cancelled = || cancel.is_some_and(|flag| flag.load(Ordering::SeqCst));
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let git_state = match options.git {
        Some(git) => Some((
            git,
            begin_git_index_state(store, git, root, true, indexed_at)?,
        )),
        None => None,
    };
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
    let work = Arc::new({
        let (root, paths, overrides) = (root.to_path_buf(), Arc::clone(&paths), scan.overrides.clone());
        move |i: usize| {
            let began = Instant::now();
            let bundle = extract_one(&root, &paths[i], &overrides, indexed_at, &frameworks_named(&frameworks));
            (bundle, began.elapsed())
        }
    });
    let mut write = |bundles: &[FileBundle]| write_bundles(store, bundles);
    let mut events = IndexPoolEvents {
        root,
        paths: &paths,
        overrides: &scan.overrides,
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
    run_watched_pool(total, threads, window, work, &mut events);
    let IndexPoolEvents { mut buffer, mut written, failure, .. } = events;
    if let Some(err) = failure {
        return Err(err);
    }
    flush_bundles(&mut buffer, &mut write, &mut result, &mut written, progress)?;
    result.cancelled = cancelled();
    result.resolution = resolve_step(store, root, options, &mut result, progress);
    synthesis_step(
        &mut result,
        || synthesize_store(store, &StoreContext::new(store, root)),
        || store.set_metadata(SYNTHESIS_PENDING_KEY, "0", indexed_at),
        || store.counts().map(|counts| counts.edges),
    );
    result.success = !result.cancelled && !matches!(result.resolution, ResolutionOutcome::Failed { .. });
    result.warnings.extend(rebuild_search(store, search));
    if let (Some((git, snapshot)), true) = (&git_state, result.success) {
        finish_git_index_state(store, *git, root, snapshot, true, &[], indexed_at)?;
    }
    result.timings.total_ms = elapsed_ms(started.elapsed());
    Ok(result)
}
