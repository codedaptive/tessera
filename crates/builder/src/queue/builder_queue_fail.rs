//! `BuilderQueue::fail`: the running job failed.

use queuekit::ObservationStatus;

use super::new_job_id::new_job_id;
use super::retry_after::retry_after;
use super::{BuilderQueue, BuilderQueueError, QueuedJob};
use ::watch_sync::WatchSyncError;

impl BuilderQueue {
    /// Finish the running job `id`, which failed with `error`, and return the id of its retry when the fork's rule
    /// gives one (`retry_after`: a catch-up that met another writer's lock, after a doubling backoff). The retry
    /// is a new job at the back of its class, one attempt up, not leased before its backoff has passed; it is
    /// written before the failed one is finished, so a builder dying between the two leaves both, never neither.
    /// Once the retry is written its id is returned whatever follows: a claim that fails leaves it unclaimed for
    /// the next lease, and an error finishing the failed row is not returned, since the retry runs either way. An
    /// error writing the retry is returned. No retry after close. `NotRunning` when `id` is not the running job.
    pub fn fail(&mut self, id: &str, error: &WatchSyncError) -> Result<Option<String>, BuilderQueueError> {
        let job = self.take_running(id)?;
        let Some(wait) = (if self.closed { None } else { retry_after(&job, error) }) else {
            self.retire(&job.id, ObservationStatus::Blocked)?;
            return Ok(None);
        };
        let not_before_ms = self.clock.now_ms().saturating_add(wait.as_millis() as u64);
        let retry = self.write(QueuedJob {
            id: new_job_id(&job.root),
            attempt: job.attempt.saturating_add(1),
            not_before_ms,
            ..job.clone()
        })?;
        // Neither error is returned: the retry is in the file and runs, and the caller must follow it.
        let _ = self.intake();
        let _ = self.retire(&job.id, ObservationStatus::Blocked);
        Ok(Some(retry))
    }
}
