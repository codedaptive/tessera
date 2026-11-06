//! `retry_after`: whether a failed job is tried again, and after how long (the fork's catch-up retry).

use std::time::Duration;

use super::{JobKind, QueuedJob};
use ::watch_sync::retry_delay;
use ::watch_sync::WatchSyncError;

/// The first wait of the fork's catch-up retry (`queueCatchUp` in `holder.ts`): 1 s, doubling per attempt.
const CATCH_UP_RETRY_BASE: Duration = Duration::from_secs(1);

/// The fork's rule: a `CatchUp` that failed because another writer holds the index (a CLI index run holds the
/// lock for a while) is retried after `1 s · 2^attempt`, capped at 30 s, with no limit on attempts, so the
/// retries back off rather than hammer the lock. Any other failure, and any other kind, is final: the watcher's
/// and the callers' own syncs pick up what it missed.
pub(super) fn retry_after(job: &QueuedJob, error: &WatchSyncError) -> Option<Duration> {
    let contended = matches!(error, WatchSyncError::LockUnavailable(_));
    (job.kind == JobKind::CatchUp && contended)
        .then(|| retry_delay(CATCH_UP_RETRY_BASE, job.attempt.saturating_add(1)))
}
