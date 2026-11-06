//! `BuilderQueue::lease`: start the next job.

use super::pick_next::pick_next;
use super::{BuilderQueue, QueuedJob};

impl BuilderQueue {
    /// The job to run now, which becomes the running job until `complete` or `fail` names it: the first waiting
    /// ready SYNC-class job, else COLD, else MAINTENANCE (`pick_next`). None while a job runs (one at a time, so
    /// one project's jobs never overlap), when nothing waiting is ready (`ready_at` says when a retry is), or once
    /// the queue is closed (`close`).
    pub fn lease(&mut self) -> Option<QueuedJob> {
        if self.closed || self.running.is_some() {
            return None;
        }
        let index = pick_next(&self.waiting, self.clock.now_ms())?;
        let job = self.waiting.remove(index);
        self.running = Some(job.clone());
        self.running_cancelled = false;
        Some(job)
    }
}
