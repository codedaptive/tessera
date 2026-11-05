//! Observe settled lease jobs through the queue (4fdda779 fences.ts:85-88).

use super::rebuild_lease::RebuildLease;
use crate::sync::BuilderQueue;

impl RebuildLease {
    /// Forget jobs this builder no longer runs or waits to run; rechecked after every announced change.
    pub(crate) fn is_idle(&mut self, queue: &BuilderQueue) -> bool {
        self.jobs.retain(|id| queue.has_job(id));
        self.jobs.is_empty()
    }
}
