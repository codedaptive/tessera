//! `ResolverPool::begin_batch`: send a batch's first chunks and return without waiting.

use super::batch_in_flight::BatchInFlight;
use super::dispatch_chunks::dispatch_chunks;
use super::pool_batch::PoolBatch;
use super::{PoolFailed, ResolverPool};
use ::shared::UnresolvedReference;

impl ResolverPool<'_> {
    /// Starts `chunks` (chunk i has index i) under the next batch number: sends as many as the workers' free slots
    /// allow, at most two each (`pick_worker`), and returns the batch for `finish_batch`, which receives the outputs.
    /// The workers resolve meanwhile, so the caller can write the previous batch, or read the next, while this one
    /// runs.
    ///
    /// It may be called while earlier begun batches are unfinished: their waiting chunks keep the free slots first,
    /// and this batch's chunks go out as the workers answer them, during the earlier batches' `finish_batch`. Each
    /// begun batch is finished in begin order. `forget_supertypes` reaches each worker after the chunks already sent
    /// to it, of any batch, which are resolved with the answers they remembered, and before every chunk sent later.
    ///
    /// Errors: `PoolFailed` once the pool has failed, or when a worker's inbox has closed, which fails it for good.
    pub(crate) fn begin_batch(&self, chunks: Vec<Vec<UnresolvedReference>>) -> Result<BatchInFlight, PoolFailed> {
        if self.failed.get() {
            return Err(PoolFailed { reason: "the pool failed on an earlier batch".into() });
        }
        let id = self.next_batch.get();
        self.next_batch.set(id + 1);
        self.open.borrow_mut().push_back(PoolBatch {
            id,
            left: chunks.len(),
            outs: Vec::with_capacity(chunks.len()),
            waiting: chunks.into_iter().enumerate(),
            ticks: Vec::new(),
        });
        dispatch_chunks(&self.inboxes, &mut self.in_flight.borrow_mut(), &mut self.open.borrow_mut())
            .map_err(|reason| self.fail(reason))?;
        Ok(BatchInFlight { id })
    }
}
