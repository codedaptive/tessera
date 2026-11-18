//! `ResolverPool::finish_batch`: receive a begun batch's outputs and merge them in chunk order.

use super::super::parallel_chunks::merge_chunks;
use super::batch_in_flight::BatchInFlight;
use super::dispatch_chunks::dispatch_chunks;
use super::pool_message::FromWorker;
use super::{ChunkOut, PoolFailed, ResolverPool};

impl ResolverPool<'_> {
    /// Receives until every chunk of `batch` is done, sending its waiting chunks as workers' `Done`s free slots, and
    /// returns the outputs concatenated in chunk-index order, never arrival order (`merge_chunks`; the fork's
    /// in-order merge, resolver-pool.ts:331-367). `tick(done)` runs on this thread with the references of this batch
    /// resolved so far, in the order the workers reported them, ticks sent before this call included; never for an
    /// empty batch.
    ///
    /// Errors: a worker's `Failed` (its store error), its `Exited` (it ended or panicked) or a closed inbox while
    /// chunks are out fails the pool for good: this call and every later batch is `PoolFailed`, and
    /// `forget_supertypes` does nothing (resolver-pool.ts:335; the fork drops a failed pool, resolution/index.ts:
    /// 2881-2882). Outputs of other chunks still out are dropped unread.
    pub(crate) fn finish_batch(
        &self,
        mut batch: BatchInFlight,
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, PoolFailed> {
        let mut done = 0;
        while batch.left > 0 {
            let message = self.outbox.recv().map_err(|_| self.fail("every worker has ended".into()))?;
            self.take(message, &mut batch, &mut done, tick)?;
        }
        Ok(merge_chunks(batch.outs))
    }

    /// Applies one worker message to `batch`: a `Tick` adds to `done` and reports it, a `Done` stores the output and
    /// fills the freed slot, a `Failed` or `Exited` fails the pool.
    fn take(
        &self,
        message: FromWorker,
        batch: &mut BatchInFlight,
        done: &mut usize,
        tick: &mut dyn FnMut(usize),
    ) -> Result<(), PoolFailed> {
        match message {
            FromWorker::Tick { resolved, .. } => {
                *done += resolved;
                tick(*done);
            }
            FromWorker::Done { worker, index, out } => {
                batch.outs.push((index, out));
                batch.left -= 1;
                batch.in_flight[worker] -= 1;
                dispatch_chunks(&self.inboxes, batch).map_err(|reason| self.fail(reason))?;
            }
            FromWorker::Failed { worker, index, reason } => {
                return Err(self.fail(format!("worker {worker} failed chunk {index}: {reason}")));
            }
            FromWorker::Exited { worker } => {
                return Err(self.fail(format!("worker {worker} ended with chunks out")));
            }
            FromWorker::Ready { .. } | FromWorker::OpenFailed { .. } => {}
        }
        Ok(())
    }
}
