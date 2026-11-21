//! `serve`: a worker's message loop.

use std::sync::mpsc::{Receiver, Sender};

use super::chunk_runner::ChunkRunner;
use super::pool_message::{FromWorker, ToWorker};

/// Runs each message from `inbox` against `runner` until the pool closes the inbox: a chunk sends a `Tick` per
/// `runner` tick, then `Done` with its output or `Failed` with the runner's error, each naming the chunk's batch;
/// `ForgetSupertypes` goes to the runner. A send fails only once the pool has gone, when nobody is left to tell, so its error is ignored.
pub(crate) fn serve(
    worker: usize,
    runner: &dyn ChunkRunner,
    inbox: Receiver<ToWorker>,
    outbox: &Sender<FromWorker>,
) {
    for message in inbox {
        match message {
            ToWorker::ForgetSupertypes(ids) => runner.forget_supertypes(&ids),
            ToWorker::Chunk { batch, index, refs } => {
                let mut tick = |resolved| {
                    let _ = outbox.send(FromWorker::Tick { worker, batch, resolved });
                };
                let reply = match runner.run(&refs, &mut tick) {
                    Ok(out) => FromWorker::Done { worker, batch, index, out },
                    Err(reason) => FromWorker::Failed { worker, batch, index, reason },
                };
                let _ = outbox.send(reply);
            }
        }
    }
}
