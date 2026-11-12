//! `resolve_step`: the resolution step over every pending reference at the end of a cold build or a sync's sweep,
//! or why it did not run.

use std::path::Path;

use super::resolve_scoped_step::resolve_scoped_step;
use super::{IndexOptions, IndexProgress, IndexResult, ResolutionOutcome};
use ::store::Store;

/// Pending references per batch when `IndexOptions::resolve_batch` is 0. The fork defaults to 5,000
/// (`resolveAndPersistBatched`, `src/resolution/index.ts:2718`); its `resolveBatchYielding` checks for a yield after
/// every reference (`maybeYield`, `src/resolution/index.ts:2561-2564`) to keep the liveness heartbeat alive during a
/// slow batch, rather than relying on batch size.
/// Tessera's CLI command watchdog (`crates/cli-index/src/index_commands/with_command_supervision.rs:11,46-51`) sees liveness
/// through real progress and database/WAL changes, never a heartbeat thread. Each persisted batch reports progress
/// and writes to the database, so batch size sets how often a sign of life arrives. At the measured debug-build
/// rate of up to about 95 ms per Rust reference at load ~60, 100 references take about 10 s, leaving room under
/// the default 60 s watchdog timeout. This is not a deadline: reference costs, writes, load and the configurable
/// timeout can vary. Batch boundaries do not change the graph (`crates/tessera/tests/sync/index_resolution.rs:246`).
pub(super) const DEFAULT_RESOLVE_BATCH: usize = 100;

/// `resolve_scoped_step` over every pending reference in `store` (no file filter): a cold build's resolution and a
/// sync's sweep (`sweep_step`). Its doc gives the outcome, the counts and the progress reports.
pub(crate) fn resolve_step(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) -> ResolutionOutcome {
    resolve_scoped_step(store, root, options, result, progress, None)
}
