//! `index_repo`: the cold build of one repository root into the store.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::count_bundle::count_bundle;
use super::elapsed_ms::elapsed_ms;
use super::flush_bundles::flush_bundles;
use super::resolve_step::resolve_step;
use super::{
    extract_one, run_extraction_pool, FileBundle, IndexOptions, IndexPhase, IndexProgress, IndexResult, IndexTimings,
    ResolutionOutcome,
};
use crate::extract::scan_directory;
use crate::store::{Store, StoreError};

/// The fork's `indexAll`, without its framework passes: discovers the files under `root` (nothing skipped on a cold
/// build), sorts them, extracts them with `extract_one` on `run_extraction_pool`'s threads, and writes them through
/// the store's writer in discovery order, `files_per_batch` files per transaction, while later files are still
/// being extracted; then resolves the stored references when `options.context` is given. `store` is expected empty
/// (a cold build adds rows; it deletes none). `progress` is called on this thread: once for scanning, once per file
/// extracted and per batch written, once per resolution batch. `cancel`, once set, stops the build after the file
/// being handed over: what was written stays written, resolution does not run, and the result says `cancelled`.
///
/// Errors: a store write that fails ends the build with that error; a file's own failure never does.
pub fn index_repo(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<IndexResult, StoreError> {
    let started = Instant::now();
    let cancelled = || cancel.is_some_and(|flag| flag.load(Ordering::SeqCst));
    progress(&IndexProgress {
        phase: IndexPhase::Scanning,
        current: 0,
        total: 0,
        current_file: None,
    });
    let mut paths = scan_directory(root, &options.scan);
    paths.sort();
    let total = paths.len();
    let mut result = IndexResult {
        success: false,
        cancelled: false,
        files_discovered: total,
        files_indexed: 0,
        files_unsupported: 0,
        files_skipped: 0,
        files_errored: 0,
        nodes_created: 0,
        edges_created: 0,
        references_stored: 0,
        errors: Vec::new(),
        resolution: ResolutionOutcome::NotRun { reason: String::new() },
        timings: IndexTimings {
            scan_ms: elapsed_ms(started.elapsed()),
            ..IndexTimings::default()
        },
    };
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let threads = match options.threads {
        0 => std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1)),
        n => n,
    };
    let window = if options.window > 0 {
        options.window
    } else {
        threads * 4
    };
    let per_batch = options.files_per_batch.max(1);
    let overrides = &options.scan.overrides;
    let (mut buffer, mut written, mut failure) = (Vec::with_capacity(per_batch), 0, None);
    let extract = |i: usize| {
        let began = Instant::now();
        (extract_one(root, &paths[i], overrides, indexed_at), began.elapsed())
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
                if let Err(err) = flush_bundles(store, &mut buffer, &mut result, &mut written, &mut *progress) {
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
    flush_bundles(store, &mut buffer, &mut result, &mut written, progress)?;
    result.cancelled = cancelled();
    result.resolution = resolve_step(store, options, &mut result, progress)?;
    result.success = !result.cancelled;
    result.timings.total_ms = elapsed_ms(started.elapsed());
    Ok(result)
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}
