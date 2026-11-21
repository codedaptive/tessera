//! `ParallelRun`: the state of one `drive_parallel` run.

use std::time::Duration;

use super::parallel_resolve::ParallelResolve;
use super::resolver_pool::ResolverPool;
use super::StoreResolution;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::store::Store;

/// What `drive_parallel` carries from batch to batch, all on the calling thread: the writer's own context and
/// resolver (sequential batches, and every write), the pool while it lives, and what adaptive engagement measures.
pub(super) struct ParallelRun<'r, 'scope> {
    pub(super) store: &'r Store,
    pub(super) ctx: &'r StoreContext<'r>,
    pub(super) resolver: &'r ReferenceResolver<'r>,
    pub(super) options: ParallelResolve,
    /// The fewest references a batch holds for the pool to take it.
    pub(super) fan_out_from: usize,
    /// Pending references when the run began.
    pub(super) total: usize,
    /// Starts a pool of the given size in the run's thread scope.
    pub(super) start: &'r mut dyn FnMut(usize) -> Option<ResolverPool<'scope>>,
    /// The pool; `None` before it starts, when it could not, and for good after it fails.
    pub(super) pool: Option<ResolverPool<'scope>>,
    /// Whether `start` was called; the pool starts at most once per run.
    pub(super) engage_tried: bool,
    /// Wall time and references of the sequential batches before any start was tried, for the projection.
    pub(super) sequential_time: Duration,
    pub(super) sequential_refs: usize,
    /// Batches run while a pool lived since the cadence last held it idle, counted to `IDLE_EVERY_BATCHES`.
    pub(super) batches_since_idle: usize,
    pub(super) out: StoreResolution,
    pub(super) progress: &'r mut dyn FnMut(usize),
}
