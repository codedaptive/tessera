//! Root-local queue activity (4fdda779 queue.ts:132-142, 190-193).

use super::{BuilderQueue, QueuedJob};

impl BuilderQueue {
    /// Whether a running or waiting job names this canonical root. Closed waiting jobs belong to the next builder.
    pub fn has_job_of(&self, root_key: &str) -> bool {
        let names_root = |job: &QueuedJob| job.root == root_key || job.also_roots.iter().any(|root| root == root_key);
        self.running.as_ref().is_some_and(names_root)
            || (!self.closed && self.waiting.iter().any(names_root))
    }
}
