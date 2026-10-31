//! `reextract`: extract a sync's added and modified files again and replace their rows.

use std::time::{Duration, Instant};

use super::prepare_replacement::prepare_replacement;
use super::sync_run::SyncRun;
use crate::store::StoreError;
use crate::sync::{
    count_bundle, elapsed_ms, extract_one, flush_bundles, pool_shape, run_extraction_pool, FileBundle, FileOutcome,
    IndexPhase, IndexProgress,
};
use crate::sync::SyncResult;

/// The fork's "index changed files" loop, on the cold build's pieces: `paths` are extracted with `extract_one` on
/// `run_extraction_pool`'s threads and handed over in order; for each, `prepare_replacement` clears its old rows
/// and adds the edges and references it moves, and the bundles are written `files_per_batch` per transaction
/// (`flush_bundles`), counted into `result.extraction`. A file whose extraction or read failed is added to
/// `result.failed`. Cancellation stops after the file being handed over, as in `index_repo`.
///
/// Returns the paths whose new rows were written, in order: what the search sidecar is told to replace.
pub(super) fn reextract(
    run: &SyncRun,
    paths: &[String],
    result: &mut SyncResult,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<Vec<String>, StoreError> {
    let (threads, window) = pool_shape(run.options);
    let per_batch = run.options.files_per_batch.max(1);
    // The pool's threads get only what extraction reads: `run` holds the options' context and git, which are not
    // shared across threads.
    let (root, overrides, indexed_at) = (run.root, &run.options.scan.overrides, run.indexed_at);
    let total = paths.len();
    let (mut buffer, mut waiting, mut written, mut count, mut failure) =
        (Vec::with_capacity(per_batch), Vec::new(), Vec::new(), 0, None);
    let extract = |i: usize| {
        let began = Instant::now();
        (extract_one(root, &paths[i], overrides, indexed_at), began.elapsed())
    };
    run_extraction_pool(total, threads, window, extract, |i, (mut bundle, took): (FileBundle, Duration)| {
        let extraction = &mut result.extraction;
        extraction.timings.extract_ms += elapsed_ms(took);
        count_bundle(extraction, &bundle);
        if matches!(bundle.outcome, FileOutcome::Deferred | FileOutcome::Failed | FileOutcome::ReadError) {
            result.failed.push(bundle.path.clone());
        }
        let current_file = Some(bundle.path.clone());
        progress(&IndexProgress { phase: IndexPhase::Parsing, current: i + 1, total, current_file });
        let began = Instant::now();
        match prepare_replacement(run.store, &mut bundle) {
            Ok(report) => {
                result.nodes_removed += report.nodes_removed;
                result.edges_reattached += report.edges_reattached;
                result.references_resurrected += report.references_resurrected;
            }
            Err(err) => {
                failure = Some(err);
                return false;
            }
        }
        result.extraction.timings.write_ms += elapsed_ms(began.elapsed());
        waiting.push(bundle.path.clone());
        buffer.push(bundle);
        if buffer.len() >= per_batch {
            if let Err(err) = flush_bundles(run.store, &mut buffer, &mut result.extraction, &mut count, progress) {
                failure = Some(err);
                return false;
            }
            written.append(&mut waiting);
        }
        !run.cancelled()
    });
    if let Some(err) = failure {
        return Err(err);
    }
    flush_bundles(run.store, &mut buffer, &mut result.extraction, &mut count, progress)?;
    written.append(&mut waiting);
    Ok(written)
}
