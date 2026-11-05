//! `index_repo`: the cold build of one repository root into the store.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::count_bundle::count_bundle;
use super::elapsed_ms::elapsed_ms;
use super::flush_bundles::flush_bundles;
use super::new_index_result::new_index_result;
use super::now_ms::now_ms;
use super::pool_shape::pool_shape;
use super::resolve_step::resolve_step;
use super::scan_index_paths::scan_index_paths;
use super::summarize_scan_skips::summarize_scan_skips;
use super::{
    detect_framework_names, extract_one, frameworks_named, run_extraction_pool, write_bundles, FileBundle, IndexOptions, IndexPhase,
    IndexProgress, IndexResult, ResolutionOutcome,
};
use crate::extract::ScanSkipStats;
use crate::store::{Store, StoreError};
use crate::sync::{begin_git_index_state, finish_git_index_state, rebuild_search, SearchSink};

/// The fork's `indexAll`: discovers the in-scope files under `root`, sorts them, and detects frameworks once
/// before parsing (`4fdda779`, `src/extraction/index.ts`:2505-2517). It
/// extracts every discovered file with `extract_one` on `run_extraction_pool`'s threads, and writes them through
/// the store's writer in sorted path order, `files_per_batch` files per transaction, while later files are still
/// being extracted; then, unless `options.resolve` is off, resolves the stored references over the store and
/// synthesizes callback edges on successful resolution (`resolve_step` with `synthesize_store`). Synthesis adds
/// its returned count to `edges_created` and `callback-synthesis` stats; its errors are ignored. `store` is
/// expected empty (a cold build deletes no row it did not write: resolution deletes
/// only the reference rows it resolved). `progress` is called on this thread: initially and per accepted file in
/// discovery's loop, per file extracted and per batch written, before resolution and after each persisted resolution
/// batch, and at the start and successful end of synthesis. `cancel` stops after the
/// file being handed over: what was written stays written, resolution does not run, and the result says
/// `cancelled`. An absent scan uses zero-config settings here; only project entry points load `codegraph.json`.
///
/// Around the writes: with `options.git`, the git state is begun before discovery and, when the build succeeded,
/// finished (`begin_git_index_state`, `finish_git_index_state`, as a full write). After them, cancelled or not,
/// `search` is rebuilt from every node the store then holds; a sidecar failure is a warning in the result.
///
/// Errors: a store write during extraction that fails ends the build with that error; a file's own failure never
/// does. A store error during resolution does not: the extraction's rows stand, the result's `resolution` is
/// `ResolutionOutcome::Failed` and `success` is false.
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
    let per_batch = options.files_per_batch.max(1);
    let overrides = &scan.overrides;
    let (mut buffer, mut written, mut failure) = (Vec::with_capacity(per_batch), 0, None);
    let mut write = |bundles: &[FileBundle]| write_bundles(store, bundles);
    let extract = |i: usize| {
        let began = Instant::now();
        (
            extract_one(root, &paths[i], overrides, indexed_at, &frameworks_named(&frameworks)),
            began.elapsed(),
        )
    };
    run_extraction_pool(
        total,
        threads,
        window,
        extract,
        |i, (bundle, took): (FileBundle, Duration)| {
            result.timings.extract_ms += elapsed_ms(took);
            count_bundle(&mut result, &bundle);
            let current_file = Some(bundle.path.clone());
            progress(&IndexProgress {
                phase: IndexPhase::Parsing,
                current: i + 1,
                total,
                current_file,
            });
            buffer.push(bundle);
            if buffer.len() >= per_batch {
                if let Err(err) = flush_bundles(
                    &mut buffer,
                    &mut write,
                    &mut result,
                    &mut written,
                    &mut *progress,
                ) {
                    failure = Some(err);
                    return false;
                }
            }
            !cancelled()
        },
    );
    if let Some(err) = failure {
        return Err(err);
    }
    flush_bundles(&mut buffer, &mut write, &mut result, &mut written, progress)?;
    result.cancelled = cancelled();
    result.resolution = resolve_step(
        store,
        root,
        options,
        &mut result,
        progress,
        Some(crate::resolve::synthesis::synthesize_store),
    );
    result.success = !result.cancelled && !matches!(result.resolution, ResolutionOutcome::Failed { .. });
    result.warnings.extend(rebuild_search(store, search));
    if let (Some((git, snapshot)), true) = (&git_state, result.success) {
        finish_git_index_state(store, *git, root, snapshot, true, &[], indexed_at)?;
    }
    result.timings.total_ms = elapsed_ms(started.elapsed());
    Ok(result)
}
