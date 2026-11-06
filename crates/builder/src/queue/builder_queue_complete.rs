//! `BuilderQueue::complete`: the running job succeeded.

use queuekit::ObservationStatus;

use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    /// Finish the running job `id`; the next `lease` may start another. `NotRunning` when `id` is not the running
    /// job. When the queue file cannot be written the job still stops running here and the error is returned; its
    /// row stays claimed, so the next builder to open the file runs it again.
    pub fn complete(&mut self, id: &str) -> Result<(), BuilderQueueError> {
        let (job, _cancelled) = self.take_running(id)?;
        self.retire(&job.id, ObservationStatus::Done)
    }
}
