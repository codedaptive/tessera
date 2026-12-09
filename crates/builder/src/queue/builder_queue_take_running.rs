//! `BuilderQueue::take_running`: end the running job's turn.

use super::{BuilderQueue, BuilderQueueError, QueuedJob};

impl BuilderQueue {
    /// The running job when its id is `id`; nothing runs after. `NotRunning` (and the running job is kept) when `id`
    /// is not the running job.
    pub(super) fn take_running(&mut self, id: &str) -> Result<QueuedJob, BuilderQueueError> {
        match self.running.take() {
            Some(job) if job.id == id => Ok(job),
            other => {
                self.running = other;
                Err(BuilderQueueError::NotRunning { id: id.to_string() })
            }
        }
    }
}
