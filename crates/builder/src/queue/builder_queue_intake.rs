//! `BuilderQueue::intake`: claim the file's waiting rows into the waiting list.

use queuekit::{ObservationStatus, QueueBackend};

use super::builder_stream::builder_stream;
use super::coalesce_target::coalesce_target;
use super::queued_job_from_kit::queued_job_from_kit;
use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    /// Claim every waiting row of the builder stream and append each to the waiting list. QueueKit's
    /// `PersistenceKitBackend::drain_available_for_stream` takes a limit; the queue passes `usize::MAX`, so one
    /// claim takes every waiting row, ordered by stamp only. The Kit's claim has no priority order. The
    /// queue keeps the waiting list and its order itself (`pick_next`). A `Sync` that a waiting one of the same root
    /// and folder already covers is finished at once (`coalesce_target`), and a
    /// row whose payload is not a builder job is finished as blocked, so neither runs. The last stamp moves up to
    /// the newest one read, so a job written after a restart is stamped after the jobs read back. A claim that
    /// succeeds clears the `unclaimed` flag; one that fails leaves it set for the next lease to try again.
    pub(super) fn intake(&mut self) -> Result<(), BuilderQueueError> {
        #[cfg(test)]
        if self.unclaimed && self.fail_submit_at == Some(self.submits) {
            self.fail_submit_at = None;
            return Err(BuilderQueueError::Kit("injected submit failure".into()));
        }
        let claimed = self.kit_call(|backend| backend.drain_available_for_stream(&builder_stream(), usize::MAX))?;
        for (row, _session) in claimed {
            let stamp = (row.submitted_at.physical_time, row.submitted_at.logical_count);
            self.last_stamp = self.last_stamp.max(stamp);
            match queued_job_from_kit(&row) {
                None => self.retire(&row.id.0, ObservationStatus::Blocked)?,
                Some(job) if coalesce_target(&self.waiting, job.kind, &job.root, job.folder.as_deref()).is_some() => {
                    self.retire(&job.id, ObservationStatus::Done)?
                }
                Some(job) => self.waiting.push(job),
            }
        }
        self.unclaimed = false;
        Ok(())
    }
}
