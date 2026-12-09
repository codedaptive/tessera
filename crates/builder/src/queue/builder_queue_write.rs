//! `BuilderQueue::write`: write a job into the queue file, not yet claimed.

use queuekit::{QueueBackend, HLC};

use super::kit_job::kit_job;
use super::next_stamp::next_stamp;
use super::{BuilderQueue, BuilderQueueError, QueuedJob};

/// The HLC node id the builder stamps with: one writer per file, so any fixed value orders correctly.
const BUILDER_NODE_ID: i32 = 1;

impl BuilderQueue {
    /// Write `job` under the next stamp and return its id. The row is in the file but not in the waiting list until
    /// a claim (`intake`) takes it, so the queue is flagged `unclaimed` until then.
    pub(super) fn write(&mut self, job: QueuedJob) -> Result<String, BuilderQueueError> {
        self.last_stamp = next_stamp(self.last_stamp, self.clock.now_ms());
        let stamp = HLC {
            physical_time: self.last_stamp.0,
            logical_count: self.last_stamp.1,
            node_id: BUILDER_NODE_ID,
        };
        let row = kit_job(&job, stamp)?;
        self.kit_call(|backend| backend.write(&row))?;
        self.unclaimed = true;
        #[cfg(test)]
        {
            self.submits += 1;
        }
        Ok(job.id)
    }
}
