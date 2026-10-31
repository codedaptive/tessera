//! `retry_delay`: how long the driver waits before retrying a failed sync.

use std::time::Duration;

/// The fork's `MAX_RETRY_BACKOFF_MS`: the backoff never sleeps absurdly long, whichever the failure mode.
pub(super) const MAX_RETRY_BACKOFF: Duration = Duration::from_secs(30);

/// The fork's exponential backoff after `retries` failures in a row (the larger of the two streaks, so interleaved
/// failures still back off): `debounce · 2^(retries − 1)`, capped at `MAX_RETRY_BACKOFF`. Prolonged contention so
/// waits longer and longer instead of hammering the lock every debounce.
pub(super) fn retry_delay(debounce: Duration, retries: u32) -> Duration {
    let doublings = retries.saturating_sub(1).min(31);
    debounce.saturating_mul(1u32 << doublings).min(MAX_RETRY_BACKOFF)
}
