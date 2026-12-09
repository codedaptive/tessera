//! `BuilderQueue::find_queued`: the first running or waiting job a predicate picks.

use super::{BuilderQueue, QueuedJob};

impl BuilderQueue {
    /// The first job `matches` picks among the running job, then the waiting ones in enqueue order; `None` when it
    /// picks none.
    pub fn find_queued(&self, matches: impl Fn(&QueuedJob) -> bool) -> Option<&QueuedJob> {
        self.running.iter().chain(&self.waiting).find(|job| matches(job))
    }
}
