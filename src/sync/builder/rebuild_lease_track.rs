//! Track a lease's queue job (4fdda779 fences.ts:79-83).

use super::rebuild_lease::RebuildLease;

impl RebuildLease {
    /// Unfence waits for this job, including when it is added while unfence is waiting.
    pub(crate) fn track(&mut self, job_id: &str) {
        self.jobs.insert(job_id.to_string());
    }
}
