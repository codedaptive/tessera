//! `BuilderQueue::has_job_of`: whether a job names a root (4fdda779 queue.ts:132-142, 190-193).

use super::{BuilderQueue, QueuedJob};

impl BuilderQueue {
    /// Whether a job running, or waiting in a queue not closed, names the canonical `root_key` as its root or among
    /// its `also_roots`: the fork's `whenRootIdle` waits while this holds. A closed queue's waiting jobs are the
    /// next builder's.
    pub fn has_job_of(&self, root_key: &str) -> bool {
        let names_root = |job: &QueuedJob| job.root == root_key || job.also_roots.iter().any(|root| root == root_key);
        self.running.as_ref().is_some_and(names_root) || (!self.closed && self.waiting.iter().any(names_root))
    }
}
