//! `pick_next`: which waiting job runs next (the fork's `pump` order).

use super::QueuedJob;

/// The index in `waiting` (enqueue order) of the job to lease at `now_ms`: first ready SYNC, else COLD, else
/// MAINTENANCE (SPEC items 10 and 16), FIFO inside each class. A retry still in backoff is skipped; none if no job is ready.
pub(super) fn pick_next(waiting: &[QueuedJob], now_ms: u64) -> Option<usize> {
    let ready = |job: &QueuedJob| job.not_before_ms <= now_ms;
    waiting
        .iter()
        .position(|job| !job.kind.is_cold() && !job.kind.is_maintenance() && ready(job))
        .or_else(|| waiting.iter().position(|job| job.kind.is_cold() && ready(job)))
        .or_else(|| waiting.iter().position(|job| job.kind.is_maintenance() && ready(job)))
}
