//! Set the process-wide default measurement bound for test processes.

use std::time::Duration;

use super::default_measurement_timeout::DEFAULT_MEASUREMENT_TIMEOUT;
use super::store_timeout::store_timeout;

/// Sets the bound every later `ChangesSinceIndexOptions::default()` uses, process-wide (the fork's `timeoutMs`).
/// Options already built keep their timeout. Values above `u64::MAX` nanoseconds saturate at that limit.
/// This is meant for test processes; production never calls it, so the default stays the fork's eight seconds.
pub fn set_default_measurement_timeout(timeout: Duration) {
    store_timeout(&DEFAULT_MEASUREMENT_TIMEOUT, timeout);
}
