//! `BuilderQueue::state`: what runs and what waits, for a status call.

use super::{BuilderQueue, QueueState};

impl BuilderQueue {
    /// The running job and the waiting ones in the order they would be leased: SYNC class, then COLD, each first
    /// in first out (the fork's `runningJob` and `waiting`, with the jobs themselves rather than counts).
    pub fn state(&self) -> QueueState {
        let (cold, sync): (Vec<_>, Vec<_>) = self.waiting.iter().cloned().partition(|job| job.kind.is_cold());
        QueueState {
            running: self.running.clone(),
            waiting: sync.into_iter().chain(cold).collect(),
        }
    }
}
