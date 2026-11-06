//! `BuilderQueue::state`: what runs and what waits, for a status call.

use super::{BuilderQueue, QueueState};

impl BuilderQueue {
    /// The running job and the waiting ones in class order: SYNC, COLD, MAINTENANCE, each first in first out
    /// (the fork's `runningJob` and `waiting`, with the jobs themselves rather than counts).
    pub fn state(&self) -> QueueState {
        let (maintenance, ordinary): (Vec<_>, Vec<_>) =
            self.waiting.iter().cloned().partition(|job| job.kind.is_maintenance());
        let (cold, sync): (Vec<_>, Vec<_>) = ordinary.into_iter().partition(|job| job.kind.is_cold());
        QueueState {
            running: self.running.clone(),
            waiting: sync.into_iter().chain(cold).chain(maintenance).collect(),
        }
    }
}
