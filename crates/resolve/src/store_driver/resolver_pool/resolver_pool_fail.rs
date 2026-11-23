//! `ResolverPool::fail`.

use super::{PoolFailed, ResolverPool};

impl ResolverPool<'_> {
    /// Marks the pool failed for good, closes its queue so the workers take no more chunks, and gives the failure.
    pub(super) fn fail(&self, reason: String) -> PoolFailed {
        self.failed.set(true);
        self.queue.close();
        PoolFailed { reason }
    }
}
