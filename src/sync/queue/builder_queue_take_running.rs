//! `BuilderQueue::take_running`: end the running job's turn.

use super::{BuilderQueue, BuilderQueueError, QueuedJob};

impl BuilderQueue {
    /// The running job when its id is `id`, and whether its root was cancelled while it ran; nothing runs after.
    /// `NotRunning` (and the running job is kept) when `id` is not the running job.
    pub(super) fn take_running(&mut self, id: &str) -> Result<(QueuedJob, bool), BuilderQueueError> {
        match self.running.take() {
            Some(job) if job.id == id => Ok((job, std::mem::take(&mut self.running_cancelled))),
            other => {
                self.running = other;
                Err(BuilderQueueError::NotRunning { id: id.to_string() })
            }
        }
    }
}
