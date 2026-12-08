//! `BuilderQueue::enqueue`: queue a job.

use super::{BuilderQueue, BuilderQueueError, JobKind};

impl BuilderQueue {
    /// Queue a `kind` job on `root` and its index folder `folder` (`None`: the default folder; `paths`: what a
    /// `WatchSync` syncs, relative to `root`; empty otherwise) and return the id of the job that will do it:
    /// `enqueue_with_also_roots` with no other roots, so it shares a waiting `Sync` of the same root and folder,
    /// writes every other job into the queue file, can return a `Kit` error after the write, and returns
    /// `Stopping` on a closed queue.
    pub fn enqueue(
        &mut self,
        kind: JobKind,
        root: &str,
        folder: Option<&str>,
        paths: &[String],
    ) -> Result<String, BuilderQueueError> {
        self.enqueue_with_also_roots(kind, root, folder, paths, &[])
    }
}
