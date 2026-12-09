//! `BuilderQueue::find_waiting`: the first waiting job a predicate picks.

use super::{BuilderQueue, QueuedJob};

impl BuilderQueue {
    /// The first job `matches` picks among the waiting ones, in enqueue order, never the running job; `None` when
    /// it picks none.
    pub fn find_waiting(&self, matches: impl Fn(&QueuedJob) -> bool) -> Option<&QueuedJob> {
        self.waiting.iter().find(|job| matches(job))
    }
}
