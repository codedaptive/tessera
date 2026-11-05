//! Queue a job with every root it reads (4fdda779 queue.ts:99-109).

use std::path::Path;

use super::coalesce_target::coalesce_target;
use super::new_job_id::new_job_id;
use super::{BuilderQueue, BuilderQueueError, JobKind, QueuedJob};
use crate::shared::git::canonical_path;

impl BuilderQueue {
    /// Persist a job, canonicalizing its additional roots now so drain does not depend on later path changes.
    /// A waiting sync is shared without another write; an error after submission can leave the job queued.
    pub fn enqueue_with_also_roots(
        &mut self,
        kind: JobKind,
        root: &str,
        paths: &[String],
        also_roots: &[String],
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
            also_roots: also_roots.iter().map(|root| canonical_path(Path::new(root)).to_string_lossy().into_owned()).collect(),
            attempt: 0,
            not_before_ms: 0,
        })
    }
}
