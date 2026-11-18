//! `dispatch_chunks`: send a batch's waiting chunks to workers with a free slot.

use std::sync::mpsc::Sender;

use super::batch_in_flight::BatchInFlight;
use super::pick_worker::pick_worker;
use super::pool_message::ToWorker;

/// Sends `batch`'s waiting chunks while some worker has a free slot (`pick_worker`), counting each in its worker's
/// `in_flight`. `Err` names a worker whose inbox has closed.
pub(super) fn dispatch_chunks(inboxes: &[Sender<ToWorker>], batch: &mut BatchInFlight) -> Result<(), String> {
    while let Some(worker) = pick_worker(&batch.in_flight) {
        let Some((index, refs)) = batch.waiting.next() else {
            return Ok(());
        };
        inboxes[worker]
            .send(ToWorker::Chunk { index, refs })
            .map_err(|_| format!("worker {worker} stopped taking chunks"))?;
        batch.in_flight[worker] += 1;
    }
    Ok(())
}
