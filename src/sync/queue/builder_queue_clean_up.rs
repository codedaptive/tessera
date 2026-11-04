//! `BuilderQueue::clean_up`: the queue's finished-row cleanup seam.

use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    /// R-14 seam for QueueKit's future drain of finished rows (moot #8741). Today this is a no-op: it returns 0,
    /// deletes nothing and touches no Kit table, so done rows accumulate. Sync does not schedule it;
    /// a caller asks for it through `BuilderClient::clean_up_queue`.
    pub fn clean_up(&mut self) -> Result<usize, BuilderQueueError> {
        #[cfg(test)]
        {
            self.clean_ups += 1;
        }
        Ok(0)
    }
}
