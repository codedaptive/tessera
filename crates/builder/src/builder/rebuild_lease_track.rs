//! `RebuildLease::track` (4fdda779 fences.ts:79-83).

use super::RebuildLease;

impl RebuildLease {
    /// Adds the queue job `job_id` to the lease's jobs; `unfence_root` waits for it, also when it is added while
    /// that wait is under way.
    pub(crate) fn track(&mut self, job_id: &str) {
        self.jobs.insert(job_id.to_string());
    }
}
