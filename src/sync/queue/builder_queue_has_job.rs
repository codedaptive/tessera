//! Queue membership for lease jobs (4fdda779 fences.ts:79-88).

use super::BuilderQueue;

impl BuilderQueue {
    /// Whether this builder still runs or will run `id`; closed waiting jobs no longer count.
    pub fn has_job(&self, id: &str) -> bool {
        self.running.as_ref().is_some_and(|job| job.id == id)
            || (!self.closed && self.waiting.iter().any(|job| job.id == id))
    }
}
