//! `BuilderQueue::submit`: write a job into the queue file and claim it.

use queuekit::{QueueBackend, HLC};

use super::kit_job::kit_job;
use super::next_stamp::next_stamp;
use super::{BuilderQueue, BuilderQueueError, QueuedJob};

/// The HLC node id the builder stamps with: one writer per file, so any fixed value orders correctly.
const BUILDER_NODE_ID: i32 = 1;

impl BuilderQueue {
    /// Write `job` under the next stamp, then claim it into the waiting list (`intake`), returning its id. Written
    /// before it is claimed, a job is in the file before any caller is told its id. An error from the claim comes
    /// after the write: the job is in the file and runs anyway (the next claim takes it, or the next builder to
    /// open the file), so a caller that enqueues again on that error can queue it twice.
    pub(super) fn submit(&mut self, job: QueuedJob) -> Result<String, BuilderQueueError> {
        self.last_stamp = next_stamp(self.last_stamp, self.clock.now_ms());
        let stamp = HLC {
            physical_time: self.last_stamp.0,
            logical_count: self.last_stamp.1,
            node_id: BUILDER_NODE_ID,
        };
        let row = kit_job(&job, stamp)?;
        self.kit_call(|backend| backend.write(&row))?;
        #[cfg(test)]
        {
            self.submits += 1;
            if self.fail_submit_at == Some(self.submits) {
                return Err(BuilderQueueError::Kit("injected submit failure".into()));
            }
        }
        self.intake()?;
        Ok(job.id)
    }
}
