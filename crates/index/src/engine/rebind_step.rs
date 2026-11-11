//! `rebind_step`: after a sync's resolution, reopen what its definition changes may bind differently, and resolve it.

use std::collections::HashSet;

use super::resurrect_stale_resolution_edges::resurrect_stale_resolution_edges;
use super::sync_run::SyncRun;
use ::resolve::store_driver::StoreResolution;
use ::store::StoreError;
use crate::resolve_step;
use crate::IndexProgress;
use crate::IndexResult;
use crate::ResolutionOutcome;

/// Failed references reopened per name, and per module, past which the name or module is left out: the fork's
/// defaults for `getRetryableFailedReferences` (fork `4fdda779`, `src/db/queries.ts`:5011). They bound one sync's
/// extra resolution when a common name gains or loses a definition.
const RETRY_PER_NAME_CEILING: usize = 500;
const RETRY_PER_MODULE_CEILING: usize = 5000;

/// The fork's rebind and failed-reference reopen after a sync's resolution (fork `4fdda779`, `src/index.ts`:1634-1656),
/// run when `result`'s resolution `Ran`, the sync was not cancelled and `delta` (`definition_delta`) names something.
/// With files added or modified (`changed`, the paths the sync re-extracted), the per-name ceiling counts only the
/// edges stored up to now (`src/index.ts`:1421); otherwise every edge counts. Edges from other files into nodes of a
/// `delta` name are turned back into pending references (`resurrect_stale_resolution_edges`), and the parked
/// references the fork retries by those names are pending again: one that failed for want of a definition, or
/// of a best match among several, can resolve once the name's definitions change. If either reopened anything, `resolve_step` runs again over every pending
/// row and its counts are added into the first run's (`counts` are the second run's); a store error there makes
/// the outcome `Failed`. A store error while reopening is returned.
pub(super) fn rebind_step(
    run: &SyncRun,
    delta: &[String],
    changed: &HashSet<String>,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<(), StoreError> {
    if result.cancelled || delta.is_empty() || !matches!(result.resolution, ResolutionOutcome::Ran(_)) {
        return Ok(());
    }
    let counted_up_to = if changed.is_empty() { None } else { Some(run.store.max_edge_id()?) };
    // The fork's retry of parked references by the names the re-extracted files carry would sit here.
    let rebound = resurrect_stale_resolution_edges(run.store, delta, changed, counted_up_to)?;
    let names: Vec<&str> = delta.iter().map(String::as_str).collect();
    let requeued = run.store.requeue_retryable_parked_references(&names, RETRY_PER_NAME_CEILING, RETRY_PER_MODULE_CEILING)?;
    if rebound == 0 && requeued == 0 {
        return Ok(());
    }
    let first_ms = result.timings.resolve_ms;
    let second = resolve_step(run.store, run.root, run.options, result, progress);
    result.timings.resolve_ms += first_ms;
    result.resolution = match (&result.resolution, second) {
        (ResolutionOutcome::Ran(first), ResolutionOutcome::Ran(second)) => ResolutionOutcome::Ran(summed(first, second)),
        (_, other) => other,
    };
    Ok(())
}

/// `first` and `second` added together, with `second`'s counts of the index after it.
fn summed(first: &StoreResolution, second: StoreResolution) -> StoreResolution {
    let mut stats = second.stats;
    stats.total += first.stats.total;
    stats.resolved += first.stats.resolved;
    stats.unresolved += first.stats.unresolved;
    for (method, count) in &first.stats.by_method {
        *stats.by_method.entry(method.clone()).or_default() += count;
    }
    StoreResolution {
        stats,
        edges: first.edges + second.edges,
        duplicate_edges: first.duplicate_edges + second.duplicate_edges,
        dropped_edges: first.dropped_edges + second.dropped_edges,
        deleted: first.deleted + second.deleted,
        parked: first.parked + second.parked,
        counts: second.counts,
    }
}
