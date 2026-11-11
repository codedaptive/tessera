//! `BuilderQueue::has_job`: whether a job is still this builder's to run (4fdda779 fences.ts:79-88).

use super::BuilderQueue;

impl BuilderQueue {
    /// Whether job `id` is running, or waiting in a queue not closed: a closed queue's waiting jobs are the next
    /// builder's.
    pub fn has_job(&self, id: &str) -> bool {
        self.running.as_ref().is_some_and(|job| job.id == id)
            || (!self.closed && self.waiting.iter().any(|job| job.id == id))
    }
}
