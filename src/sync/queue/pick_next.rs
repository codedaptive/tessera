//! `pick_next`: which waiting job runs next (the fork's `pump` order).

use super::QueuedJob;

/// The index in `waiting` (enqueue order) of the job to lease at `now_ms`: the first SYNC-class job, else the
/// first COLD-class job (SPEC item 10), skipping a retry whose backoff has not passed. None when nothing is ready.
pub(super) fn pick_next(waiting: &[QueuedJob], now_ms: u64) -> Option<usize> {
    let ready = |job: &QueuedJob| job.not_before_ms <= now_ms;
    waiting
        .iter()
        .position(|job| !job.kind.is_cold() && ready(job))
        .or_else(|| waiting.iter().position(|job| job.kind.is_cold() && ready(job)))
}
