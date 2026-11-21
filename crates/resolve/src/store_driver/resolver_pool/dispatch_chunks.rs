//! `dispatch_chunks`: send the begun batches' waiting chunks to workers with a free slot.

use std::collections::VecDeque;
use std::sync::mpsc::Sender;

use super::pick_worker::pick_worker;
use super::pool_batch::PoolBatch;
use super::pool_message::ToWorker;

/// Sends waiting chunks while some worker has a free slot (`pick_worker`), counting each in its worker's
/// `in_flight`: every waiting chunk of the earliest begun batch in `open` before any of the next, so a slot freed
/// while a batch finishes goes to that batch's chunks first and else to the later batch's, which then runs during the
/// earlier one's last chunks. Each chunk carries its batch's number. `Err` names a worker whose inbox has closed.
pub(super) fn dispatch_chunks(
    inboxes: &[Sender<ToWorker>],
    in_flight: &mut [usize],
    open: &mut VecDeque<PoolBatch>,
) -> Result<(), String> {
    for batch in open.iter_mut() {
        while let Some(worker) = pick_worker(in_flight) {
            let Some((index, refs)) = batch.waiting.next() else {
                break;
            };
            inboxes[worker]
                .send(ToWorker::Chunk { batch: batch.id, index, refs })
                .map_err(|_| format!("worker {worker} stopped taking chunks"))?;
            in_flight[worker] += 1;
        }
    }
    Ok(())
}
