//! `BuilderQueue::ready_at`: when a waiting job can next be leased.

use super::BuilderQueue;

impl BuilderQueue {
    /// The queue clock's milliseconds from which a waiting job is ready (at or before now when one is ready
    /// already; later when every waiting job is a retry in its backoff), so a builder with nothing running knows
    /// how long to sleep before `lease`. A row written but not yet claimed is not counted until a lease claims it.
    /// None when nothing waits or the queue is closed (`close`).
    pub fn ready_at(&self) -> Option<u64> {
        if self.closed {
            return None;
        }
        self.waiting.iter().map(|job| job.not_before_ms).min()
    }
}
