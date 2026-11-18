//! `ResolverPool::fail`.

use super::{PoolFailed, ResolverPool};

impl ResolverPool<'_> {
    /// Marks the pool failed for good and gives the failure.
    pub(super) fn fail(&self, reason: String) -> PoolFailed {
        self.failed.set(true);
        PoolFailed { reason }
    }
}
