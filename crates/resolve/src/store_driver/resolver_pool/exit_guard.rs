//! `ExitGuard`: a worker thread's last word.

use std::sync::mpsc::Sender;

use super::pool_message::FromWorker;

/// Held by every worker thread for its whole life: dropping it sends `Exited`, however the thread ends, a panic
/// included, so a pool waiting on its outbox learns of a dead worker instead of waiting for it.
pub(super) struct ExitGuard {
    pub(super) worker: usize,
    pub(super) outbox: Sender<FromWorker>,
}

impl Drop for ExitGuard {
    fn drop(&mut self) {
        let _ = self.outbox.send(FromWorker::Exited { worker: self.worker });
    }
}
