//! `ResolverPool::begin_batch`: send a batch's first chunks and return without waiting.

use super::batch_in_flight::BatchInFlight;
use super::dispatch_chunks::dispatch_chunks;
use super::{PoolFailed, ResolverPool};
use ::shared::UnresolvedReference;

impl ResolverPool<'_> {
    /// Starts `chunks` (chunk i has index i): sends as many as the workers' slots allow, at most two each
    /// (`pick_worker`), and returns the batch for `finish_batch`, which receives the outputs and sends the rest. The
    /// workers resolve meanwhile, so the caller can write the previous batch while this one runs.
    ///
    /// One batch in flight per pool: the caller finishes each begun batch before it begins or resolves another, or
    /// the next batch would receive this one's outputs. `forget_supertypes` sent while a batch is in flight reaches
    /// the workers after that batch's chunks already sent, which are resolved with the answers they remembered.
    ///
    /// Errors: `PoolFailed` once the pool has failed, or when a worker's inbox has closed, which fails it for good.
    pub(crate) fn begin_batch(&self, chunks: Vec<Vec<UnresolvedReference>>) -> Result<BatchInFlight, PoolFailed> {
        if self.failed.get() {
            return Err(PoolFailed { reason: "the pool failed on an earlier batch".into() });
        }
        let mut batch = BatchInFlight {
            left: chunks.len(),
            outs: Vec::with_capacity(chunks.len()),
            waiting: chunks.into_iter().enumerate(),
            in_flight: vec![0; self.inboxes.len()],
        };
        dispatch_chunks(&self.inboxes, &mut batch).map_err(|reason| self.fail(reason))?;
        Ok(batch)
    }
}
