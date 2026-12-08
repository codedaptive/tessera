//! `BuilderQueue::enqueue_with_also_roots`: queue a job with the other roots it reads (4fdda779 queue.ts:99-109).

use std::path::Path;

use super::coalesce_target::coalesce_target;
use super::new_job_id::new_job_id;
use super::{BuilderQueue, BuilderQueueError, JobKind, QueuedJob};
use ::shared::git::canonical_path;

impl BuilderQueue {
    /// Queue a `kind` job on `root` and its index folder `folder` (`None`: the default folder; `paths`: what a
    /// `WatchSync` syncs, relative to `root`; empty otherwise) that also reads `also_roots`, kept canonical so a
    /// release finds it however a root is spelled later; return the id of the job that will do it. A `Sync` of a
    /// root and folder that already have one waiting returns that job's id and writes nothing (the fork's
    /// coalescing, keyed by root and folder); every other call writes a job into the queue file, where it waits
    /// until it is leased, cancelled, or a later builder runs it. A `Kit` error can come after the write
    /// (`submit`): the job then runs anyway, so enqueuing again on an error can queue it twice. A closed queue
    /// returns `Stopping` without coalescing or writing (4fdda779 queue.ts:100).
    pub fn enqueue_with_also_roots(
        &mut self,
        kind: JobKind,
        root: &str,
        folder: Option<&str>,
        paths: &[String],
        also_roots: &[String],
    ) -> Result<String, BuilderQueueError> {
        if self.closed {
            return Err(BuilderQueueError::Stopping);
        }
        if let Some(shared) = coalesce_target(&self.waiting, kind, root, folder) {
            return Ok(shared.id.clone());
        }
        self.submit(QueuedJob {
            id: new_job_id(root),
            kind,
            root: root.to_string(),
            folder: folder.map(str::to_string),
            paths: paths.to_vec(),
            also_roots: also_roots
                .iter()
                .map(|other| canonical_path(Path::new(other)).to_string_lossy().into_owned())
                .collect(),
            attempt: 0,
            not_before_ms: 0,
        })
    }
}
