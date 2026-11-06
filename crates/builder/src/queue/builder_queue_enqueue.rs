//! `BuilderQueue::enqueue`: queue a job.

use super::coalesce_target::coalesce_target;
use super::new_job_id::new_job_id;
use super::{BuilderQueue, BuilderQueueError, JobKind, QueuedJob};

impl BuilderQueue {
    /// Queue a `kind` job on `root` (`paths`: what a `WatchSync` syncs, relative to `root`; empty otherwise) and
    /// return the id of the job that will do it. A `Sync` of a root that already has one waiting returns that
    /// job's id and writes nothing (the fork's coalescing); every other call writes a job into the queue file,
    /// where it waits until it is leased, cancelled, or a later builder runs it. A `Kit` error can come after the
    /// write (`submit`): the job then runs anyway, so enqueuing again on an error can queue it twice.
    /// A closed queue returns `Stopping` without coalescing or writing (4fdda779 queue.ts:100).
    pub fn enqueue(
        &mut self,
        kind: JobKind,
        root: &str,
        paths: &[String],
    ) -> Result<String, BuilderQueueError> {
        if self.closed {
            return Err(BuilderQueueError::Stopping);
        }
        if let Some(shared) = coalesce_target(&self.waiting, kind, root) {
            return Ok(shared.id.clone());
        }
        self.submit(QueuedJob {
            id: new_job_id(root),
            kind,
            root: root.to_string(),
            paths: paths.to_vec(),
            attempt: 0,
            not_before_ms: 0,
        })
    }
}
