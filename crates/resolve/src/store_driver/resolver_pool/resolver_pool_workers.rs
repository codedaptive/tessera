//! `ResolverPool::workers`.

use super::ResolverPool;

impl ResolverPool<'_> {
    /// How many worker threads the pool runs (2 to 4).
    pub(crate) fn workers(&self) -> usize {
        self.handles.len()
    }
}
