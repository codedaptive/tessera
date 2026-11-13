//! `VirtualClock`: a test's clock for `run_watched_pool`, moved only by the pool's timed waits.

use std::sync::Mutex;
use std::time::Duration;

/// Starts at zero and stands still until the pool would wait up to `d`: then it moves forward by `d` and the pool
/// does not wait. An item's late and abandonment times are reached at once, at exact clock readings.
pub(crate) struct VirtualClock {
    pub(super) now: Mutex<Duration>,
}
