//! `resolve_step`: the resolution step at the end of a cold build or a sync, or why it did not run.

use std::path::Path;
use std::time::Instant;

use super::elapsed_ms::elapsed_ms;
use super::{IndexOptions, IndexPhase, IndexProgress, IndexResult, ResolutionOutcome};
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::resolve::store_driver::resolve_store_references_with_progress;
use ::store::Store;

/// Pending references per batch when `IndexOptions::resolve_batch` is 0. The fork defaults to 5,000
/// (`src/resolution/index.ts:2562`); its `resolveBatchYielding` yields after every reference to keep the liveness
/// heartbeat alive during a slow batch (`index.ts:2364-2366`), rather than relying on batch size.
/// Tessera's CLI command watchdog (`crates/cli-index/src/index_commands/with_command_supervision.rs:11,46-51`) sees liveness
/// through real progress and database/WAL changes, never a heartbeat thread. Each persisted batch reports progress
/// and writes to the database, so batch size sets how often a sign of life arrives. At the measured debug-build
/// rate of up to about 95 ms per Rust reference at load ~60, 100 references take about 10 s, leaving room under
/// the default 60 s watchdog timeout. This is not a deadline: reference costs, writes, load and the configurable
/// timeout can vary. Batch boundaries do not change the graph (`crates/tessera/tests/sync/index_resolution.rs:246`).
const DEFAULT_RESOLVE_BATCH: usize = 100;

/// Resolves every pending reference in `store` when the build was not cancelled and `options.resolve` is set:
/// `resolve_store_references_with_progress` over a fresh `StoreContext` on `store` and `root`, with a fresh
/// `JsImportResolver` as the import strategy (the ES family's; it reads the project's aliases and workspace packages
/// through the context on first use, and its caches hold for this one run). The edges written are added to
/// `result.edges_created` and the time to its `resolve_ms`. Otherwise says why it did not run.
///
/// A store error, returned by the driver or kept by the context after the run (`take_error`), is
/// `ResolutionOutcome::Failed`: never an empty `Ran`. `progress` gets a `Resolving` report before the run (0) and
/// one after each batch the driver persists (the references tried so far in the run), out of the references the
/// build stored; a run stopped by a store error keeps the reports of the batches before it. A sync passes its
/// re-extraction's result: every pending reference is tried, not only the ones that sync stored, so the count can
/// pass that total; a sync's second run (`rebind_step`) reports again from 0 against the same total.
pub(crate) fn resolve_step(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) -> ResolutionOutcome {
    if result.cancelled || !options.resolve {
        let reason = if result.cancelled {
            "the build was cancelled before resolution"
        } else {
            "resolution was turned off (IndexOptions::resolve)"
        };
        return ResolutionOutcome::NotRun { reason: reason.into() };
    }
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
    report(0);
    let ctx = StoreContext::new(store, root);
    let imports = JsImportResolver::new();
    let run = resolve_store_references_with_progress(store, &ctx, Some(&imports), batch, &mut report);
    let outcome = match (run, ctx.take_error()) {
        (Err(err), _) | (Ok(_), Some(err)) => ResolutionOutcome::Failed { error: err.to_string() },
        (Ok(run), None) => {
            result.edges_created += run.edges;
            ResolutionOutcome::Ran(run)
        }
    };
    result.timings.resolve_ms = elapsed_ms(began.elapsed());
    outcome
}
