//! `ResolverPool`'s drop: no worker outlives the pool.

use super::ResolverPool;

impl Drop for ResolverPool<'_> {
    /// Closes every inbox, so each worker ends its loop once the chunks already sent to it are done, then joins every thread.
    /// A worker's panic was already reported as its `Exited`; it is not raised again here, and joining it here
    /// keeps the scope from raising it either.
    fn drop(&mut self) {
        self.inboxes.clear();
        for handle in self.handles.drain(..) {
            let _ = handle.join();
        }
    }
}
