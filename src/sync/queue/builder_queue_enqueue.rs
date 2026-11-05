//! `BuilderQueue::enqueue`: queue a job of one root.

use super::{BuilderQueue, BuilderQueueError, JobKind};

impl BuilderQueue {
    /// Queue a job with no additional roots (4fdda779 queue.ts:99-109). A waiting `Sync` of this root is
    /// shared; a closed queue refuses. An error after the durable write can leave the job queued.
    pub fn enqueue(
        &mut self,
        kind: JobKind,
        root: &str,
        paths: &[String],
    ) -> Result<String, BuilderQueueError> {
        self.enqueue_with_also_roots(kind, root, paths, &[])
    }
}
