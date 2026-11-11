//! `RebuildLease::is_idle` (4fdda779 fences.ts:85-88).

use super::RebuildLease;
use crate::BuilderQueue;

impl RebuildLease {
    /// Forgets the tracked jobs `queue` no longer runs or will run (`BuilderQueue::has_job`), then answers whether
    /// none is left. The fork awaits its job promises; here the caller rechecks after each change of the queue.
    pub(crate) fn is_idle(&mut self, queue: &BuilderQueue) -> bool {
        self.jobs.retain(|id| queue.has_job(id));
        self.jobs.is_empty()
    }
}
