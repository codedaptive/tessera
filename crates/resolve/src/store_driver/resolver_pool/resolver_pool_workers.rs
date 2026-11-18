//! `ResolverPool::workers`.

use super::ResolverPool;

impl ResolverPool<'_> {
    /// How many worker threads the pool runs (2 to 16). Test-only: the pool's tests check the size `start` gives; the
    /// driver never needs it.
    #[cfg(test)]
    pub(crate) fn workers(&self) -> usize {
        self.handles.len()
    }
}
