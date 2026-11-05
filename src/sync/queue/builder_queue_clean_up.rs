//! `BuilderQueue::clean_up`: the queue's finished-row cleanup seam.

use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    /// R-14 seam for QueueKit's drain of finished rows (moot #8741). This no-op returns 0, deletes nothing and
    /// touches no Kit table, so done rows accumulate. The maintenance window's first step and
    /// `BuilderClient::clean_up_queue` both call it.
    pub fn clean_up(&mut self) -> Result<usize, BuilderQueueError> {
        #[cfg(test)]
        {
            self.clean_ups += 1;
            if let Some(error) = self.clean_up_error.clone() {
                return Err(error);
            }
        }
        Ok(0)
    }
}
