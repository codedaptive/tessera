//! `ResolverPool::resolve_batch`: one batch's chunks across the workers, merged in chunk order.

use std::cell::Cell;
use std::sync::mpsc::Sender;

use super::merge_chunk_outs::merge_chunk_outs;
use super::pick_worker::pick_worker;
use super::pool_message::{FromWorker, ToWorker};
use super::{ChunkOut, PoolFailed, ResolverPool};
use ::shared::UnresolvedReference;

impl ResolverPool<'_> {
    /// Resolves `chunks` (chunk i has index i) and returns their outputs concatenated in index order, never arrival
    /// order (`merge_chunk_outs`; the fork's in-order merge, resolver-pool.ts:331-367). Each chunk goes to the worker
    /// with the fewest in flight, at most two each (`pick_worker`); a worker's `Done` frees a slot for the next.
    /// `tick(done)` runs on this thread with the references of this batch resolved so far, as the workers report
    /// them; never for an empty batch. Empty `chunks` give an empty output.
    ///
    /// Errors: a worker's `Failed` (its store error), its `Exited` (it ended or panicked) or a closed inbox while
    /// chunks are out fails the pool for good: this call and every later one is `PoolFailed`, and
    /// `forget_supertypes` does nothing (resolver-pool.ts:335; the fork drops a failed pool, resolution/index.ts:
    /// 2881-2882). Outputs of other chunks still out are dropped unread.
    pub fn resolve_batch(
        &self,
        chunks: Vec<Vec<UnresolvedReference>>,
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, PoolFailed> {
        if self.failed.get() {
            return Err(PoolFailed { reason: "the pool failed on an earlier batch".into() });
        }
        let mut outs: Vec<Option<ChunkOut>> = (0..chunks.len()).map(|_| None).collect();
        let mut waiting = chunks.into_iter().enumerate();
        let mut in_flight = vec![0; self.inboxes.len()];
        let (mut left, mut done) = (outs.len(), 0);
        dispatch(&self.inboxes, &mut waiting, &mut in_flight).map_err(|r| fail(&self.failed, r))?;
        while left > 0 {
            match self.outbox.recv() {
                Ok(FromWorker::Tick { resolved, .. }) => {
                    done += resolved;
                    tick(done);
                }
                Ok(FromWorker::Done { worker, index, out }) => {
                    outs[index] = Some(out);
                    left -= 1;
                    in_flight[worker] -= 1;
                    dispatch(&self.inboxes, &mut waiting, &mut in_flight).map_err(|r| fail(&self.failed, r))?;
                }
                Ok(FromWorker::Failed { worker, index, reason }) => {
                    return Err(fail(&self.failed, format!("worker {worker} failed chunk {index}: {reason}")));
                }
                Ok(FromWorker::Exited { worker }) => {
                    return Err(fail(&self.failed, format!("worker {worker} ended with chunks out")));
                }
                Ok(FromWorker::Ready { .. } | FromWorker::OpenFailed { .. }) => {}
                Err(_) => return Err(fail(&self.failed, "every worker has ended".into())),
            }
        }
        Ok(merge_chunk_outs(outs.into_iter().flatten()))
    }
}

/// Sends waiting chunks while some worker has a free slot. `Err` names a worker whose inbox has closed.
fn dispatch(
    inboxes: &[Sender<ToWorker>],
    waiting: &mut impl Iterator<Item = (usize, Vec<UnresolvedReference>)>,
    in_flight: &mut [usize],
) -> Result<(), String> {
    while let Some(worker) = pick_worker(in_flight) {
        let Some((index, refs)) = waiting.next() else {
            return Ok(());
        };
        inboxes[worker]
            .send(ToWorker::Chunk { index, refs })
            .map_err(|_| format!("worker {worker} stopped taking chunks"))?;
        in_flight[worker] += 1;
    }
    Ok(())
}

/// Marks the pool failed for good and gives the failure.
fn fail(failed: &Cell<bool>, reason: String) -> PoolFailed {
    failed.set(true);
    PoolFailed { reason }
}
