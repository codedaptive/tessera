//! `resolve_step`: the resolution step at the end of a cold build or a sync, or why it did not run.

use std::path::Path;
use std::time::Instant;

use super::elapsed_ms::elapsed_ms;
use super::{IndexOptions, IndexPhase, IndexProgress, IndexResult, ResolutionOutcome};
use crate::resolve::import_resolver::JsImportResolver;
use crate::resolve::store_context::StoreContext;
use crate::resolve::store_driver::resolve_store_references_with_progress;
use crate::store::{Store, StoreError};

/// Pending references per batch when `IndexOptions::resolve_batch` is 0. The fork defaults to 5,000
/// (`src/resolution/index.ts:2562`); its `resolveBatchYielding` yields after every reference to keep the liveness
/// heartbeat alive during a slow batch (`index.ts:2364-2366`), rather than relying on batch size.
/// Tessera's CLI command watchdog (`src/cli/index_commands/with_command_supervision.rs:11,46-51`) sees liveness
/// through real progress and database/WAL changes, never a heartbeat thread. Each persisted batch reports progress
/// and writes to the database, so batch size sets how often a sign of life arrives. At the measured debug-build
/// rate of up to about 95 ms per Rust reference at load ~60, 100 references take about 10 s, leaving room under
/// the default 60 s watchdog timeout. This is not a deadline: reference costs, writes, load and the configurable
/// timeout can vary. Batch boundaries do not change the graph (`tests/sync/index_resolution.rs`).
const DEFAULT_RESOLVE_BATCH: usize = 100;

// Fork 4fdda779, callback-synthesizer.ts:5458-5460:
// SYNTH_PROGRESS_STEPS = SYNTH_PASSES.length + FIXED_SYNTH_STEPS.
// Tessera's total is smaller than the fork's because fewer passes are ported.
const FIXED_SYNTH_STEPS: usize = 4;

/// Resolves every pending reference in `store` when the build was not cancelled and `options.resolve` is set:
/// `resolve_store_references_with_progress` over a fresh `StoreContext` on `store` and `root`, with a fresh
/// `JsImportResolver` as the import strategy (the ES family's; it reads the project's aliases and workspace packages
/// through the context on first use, and its caches hold for this one run). The driver's edges are added to
/// `result.edges_created`. Otherwise says why it did not run.
///
/// Cold builds pass `synthesize`; syncs pass `None` (fork 4fdda779, `src/index.ts:1615,1773`). After successful
/// resolution with no context error, synthesis uses the same context (`src/resolution/index.ts:3225-3245`). Its
/// returned count is recorded as `callback-synthesis` and added to `result.edges_created`, even when zero; it is
/// the merged synthesis count, not a store-count delta (`src/resolution/callback-synthesizer.ts:5712-5719`).
/// `run.edges` and `run.counts` remain the driver's values. A synthesis error is silently ignored, leaving `Ran`
/// without the synthesis key (`src/resolution/index.ts:3242-3244`). Resolution and synthesis time both fall in
/// `resolve_ms`. Linking reports bracket synthesis: 0/total before the call (callback-synthesizer.ts:5518),
/// total/total after success. The fork reports per-pass counts in between (5531-5532, 5590-5591); this port
/// reports only the two ends because `synthesize_store` has no progress callback. On failure the fork swallows
/// the synthesis error (`src/resolution/index.ts:3233-3244`), so the start report stands without an end report.
///
/// A store error, returned by the driver or kept by the context after the run (`take_error`), is
/// `ResolutionOutcome::Failed`: never an empty `Ran`. `progress` gets a `Resolving` report before the run (0) and
/// one after each batch the driver persists (the references tried so far in the run), out of the references the
/// build stored; a run stopped by a store error keeps the reports of the batches before it. A sync passes its
/// re-extraction's result: every pending reference is tried, not only the ones that sync stored, so the count can
/// pass that total.
pub(in crate::sync) fn resolve_step(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    synthesize: Option<fn(&Store, &StoreContext<'_>) -> Result<usize, StoreError>>,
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
    let ctx = StoreContext::new(store, root);
    let imports = JsImportResolver::new();
    let run = {
        let mut report = |current| {
            progress(&IndexProgress {
                phase: IndexPhase::Resolving,
                current,
                total,
                current_file: None,
            })
        };
        report(0);
        resolve_store_references_with_progress(store, &ctx, Some(&imports), batch, &mut report)
    };
    let outcome = match (run, ctx.take_error()) {
        (Err(err), _) | (Ok(_), Some(err)) => ResolutionOutcome::Failed { error: err.to_string() },
        (Ok(mut run), None) => {
            result.edges_created += run.edges;
            if let Some(synthesize) = synthesize {
                let steps = crate::resolve::synthesis::synth_passes().len() + FIXED_SYNTH_STEPS;
                progress(&IndexProgress {
                    phase: IndexPhase::Linking,
                    current: 0,
                    total: steps,
                    current_file: None,
                });
                if let Ok(n) = synthesize(store, &ctx) {
                    run.stats.by_method.insert("callback-synthesis".into(), n);
                    result.edges_created += n;
                    progress(&IndexProgress {
                        phase: IndexPhase::Linking,
                        current: steps,
                        total: steps,
                        current_file: None,
                    });
                }
            }
            ResolutionOutcome::Ran(run)
        }
    };
    result.timings.resolve_ms = elapsed_ms(began.elapsed());
    outcome
}
