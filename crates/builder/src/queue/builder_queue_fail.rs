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
    /// No retry after close or for a root cancelled while the job ran. `NotRunning` when `id` is not the running job.
    pub fn fail(&mut self, id: &str, error: &WatchSyncError) -> Result<Option<String>, BuilderQueueError> {
        let (job, cancelled) = self.take_running(id)?;
        let wait = if self.closed || cancelled { None } else { retry_after(&job, error) };
        let retry = match wait {
            Some(wait) => {
                let not_before_ms = self.clock.now_ms().saturating_add(wait.as_millis() as u64);
                Some(self.submit(QueuedJob {
                    id: new_job_id(&job.root),
                    attempt: job.attempt.saturating_add(1),
                    not_before_ms,
                    ..job.clone()
                })?)
            }
            None => None,
        };
        self.retire(&job.id, ObservationStatus::Blocked)?;
        Ok(retry)
    }
}
