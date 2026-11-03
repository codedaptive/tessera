//! `start_service`: start the builder service, waiting out a dead builder's queue lease.

use std::time::Duration;

use crate::sync::BuilderQueueError;

/// Calls `start` until it gives anything but `BuilderQueueError::Busy`, calling `wait(retry)` between tries, for at
/// most `busy_wait` of waits in all; then the last `Busy` is returned. Run once this process holds the state folder's
/// `builder.pid`, so no other live builder uses its queue: a `Busy` is the lease of a builder that died, which
/// QueueKit lets go of once its heartbeat is older than the lease's TTL (`queuekit::DRAIN_LEASE_TTL_SECS`).
pub(super) fn start_service<T>(
    mut start: impl FnMut() -> Result<T, BuilderQueueError>,
    mut wait: impl FnMut(Duration),
    busy_wait: Duration,
    retry: Duration,
) -> Result<T, BuilderQueueError> {
    let mut waited = Duration::ZERO;
    loop {
        match start() {
            Err(BuilderQueueError::Busy { .. }) if waited < busy_wait && !retry.is_zero() => {
                wait(retry);
                waited += retry;
            }
            other => return other,
        }
    }
}
