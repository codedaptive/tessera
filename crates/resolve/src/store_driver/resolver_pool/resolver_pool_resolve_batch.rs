//! `ResolverPool::resolve_batch`: one batch's chunks across the workers, merged in chunk order.

use super::{ChunkOut, PoolFailed, ResolverPool};
use ::shared::UnresolvedReference;

impl ResolverPool<'_> {
    /// Resolves `chunks` (chunk i has index i) and returns their outputs concatenated in index order, never arrival
    /// order (`merge_chunks`; the fork's in-order merge, resolver-pool.ts:331-367): `begin_batch`, then
    /// `finish_batch`, so its chunks go out after the waiting chunks of a batch begun before it. Each chunk goes to
    /// the worker with the fewest in flight, at most two each (`pick_worker`); a worker's `Done` frees a slot for the
    /// next. `tick(done)` runs on this thread with the references of this batch resolved so far, as the workers
    /// report them; never for an empty batch. Empty `chunks` give an empty output.
    ///
    /// Errors: `PoolFailed` once the pool has failed; a worker's `Failed` (its store error), its `Exited` (it ended or
    /// panicked) or a closed inbox while chunks are out fails the pool for good: this call and every later one is
    /// `PoolFailed`, and `forget_supertypes` does nothing (resolver-pool.ts:335; the fork drops a failed pool,
    /// resolution/index.ts:2881-2882). Outputs of other chunks still out are dropped unread.
    pub(crate) fn resolve_batch(
        &self,
        chunks: Vec<Vec<UnresolvedReference>>,
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, PoolFailed> {
        self.finish_batch(self.begin_batch(chunks)?, tick)
    }
}
