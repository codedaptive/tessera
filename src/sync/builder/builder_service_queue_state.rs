//! `BuilderService::queue_state`: a read-only snapshot of the builder's jobs.

use super::BuilderService;
use crate::sync::QueueState;

impl BuilderService {
    /// The running job and the waiting jobs in lease order, for status and tests.
    pub fn queue_state(&self) -> QueueState {
        self.shared.lock().queue.state()
    }
}
