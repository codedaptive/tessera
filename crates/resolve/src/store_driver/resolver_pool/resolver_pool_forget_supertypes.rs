//! `ResolverPool::forget_supertypes`.

use super::pool_message::ToWorker;
use super::ResolverPool;

impl ResolverPool<'_> {
    /// Tells every worker to drop its remembered supertype answers for `ids` (`StoreContext::forget_supertypes`), as
    /// the sequential driver does on its own context after writing a batch (`persist_batch`). Each inbox is FIFO,
    /// so this reaches every worker before any chunk sent after it: chunks of any begun batch already sent are
    /// resolved with the answers remembered before it, and those still waiting for a slot are sent later and read the
    /// answers again. Does nothing once the pool has failed. A worker that
    /// has ended misses it; the next batch with chunks then reports that worker's exit (one with no chunks returns at
    /// once, reading nothing).
    pub(crate) fn forget_supertypes(&self, ids: &[String]) {
        if self.failed.get() {
            return;
        }
        for inbox in &self.inboxes {
            let _ = inbox.send(ToWorker::ForgetSupertypes(ids.to_vec()));
        }
    }
}
