//! `resolve_step`: the resolution step at the end of a cold build or a sync, or why it did not run.

use std::time::Instant;

use super::elapsed_ms::elapsed_ms;
use super::{resolve_pending, IndexOptions, IndexPhase, IndexProgress, IndexResult, ResolutionOutcome};
use crate::store::{Store, StoreError};

/// Pending references read per resolution batch when `IndexOptions::resolve_batch` is 0: large enough that the
/// per-batch transaction is a small share of the work, small enough to keep one batch's references in memory.
const DEFAULT_RESOLVE_BATCH: usize = 5_000;

/// Runs `resolve_pending` over `store` with `options.context` when the build was not cancelled and a context was
/// given, adding the edges it wrote and its time to `result`; otherwise says why it did not run. `progress` gets a
/// `Resolving` report per batch, out of the references the build stored. A sync passes its re-extraction's result:
/// every pending reference is tried, not only the ones that sync stored, so its count can pass that total.
pub(in crate::sync) fn resolve_step(
    store: &Store,
    options: &IndexOptions,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<ResolutionOutcome, StoreError> {
    let Some(ctx) = options.context.filter(|_| !result.cancelled) else {
        let reason = if result.cancelled {
            "the build was cancelled before resolution"
        } else {
            "no resolution context was given (the store-backed one is the resolve lane's resolve-store-context, \
             not landed yet)"
        };
        return Ok(ResolutionOutcome::NotRun { reason: reason.into() });
    };
    let began = Instant::now();
    let total = result.references_stored;
    let batch = if options.resolve_batch > 0 {
        options.resolve_batch
    } else {
        DEFAULT_RESOLVE_BATCH
    };
    let mut report = |current| {
        progress(&IndexProgress {
            phase: IndexPhase::Resolving,
            current,
            total,
            current_file: None,
        })
    };
    let outcome = resolve_pending(store, ctx, options.imports, batch, &mut report)?;
    if let ResolutionOutcome::Ran { edges, .. } = outcome {
        result.edges_created += edges;
    }
    result.timings.resolve_ms = elapsed_ms(began.elapsed());
    Ok(outcome)
}
