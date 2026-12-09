//! `BuilderQueue::submit`: write a job into the queue file and claim it.

use super::{BuilderQueue, BuilderQueueError, QueuedJob};

impl BuilderQueue {
    /// Write `job` under the next stamp (`write`), then claim it into the waiting list (`intake`), returning its id.
    /// Written before it is claimed, a job is in the file before any caller is told its id. An error from the claim
    /// comes after the write: the job stays in the file, flagged unclaimed, and the next lease (or submit, or the
    /// next builder to open the file) claims it and runs it, so a caller that enqueues again on that error can queue
    /// it twice.
    pub(super) fn submit(&mut self, job: QueuedJob) -> Result<String, BuilderQueueError> {
        let id = self.write(job)?;
        self.intake()?;
        Ok(id)
    }
}
