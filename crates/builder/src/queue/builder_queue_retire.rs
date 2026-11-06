//! `BuilderQueue::retire`: finish one claimed row of the queue file.

use queuekit::{JobId, ObservationStatus, QueueBackend};

use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    /// Mark the claimed row `id` finished with `status`, so no builder runs it again: `Done` for a job that ran
    /// or was coalesced, `Blocked` for one that failed or could not be read, `DoneWithConcerns` for one cancelled.
    pub(super) fn retire(&mut self, id: &str, status: ObservationStatus) -> Result<(), BuilderQueueError> {
        let id = JobId(id.to_string());
        self.kit_call(|backend| backend.complete(&id, status, Vec::new()))
    }
}
