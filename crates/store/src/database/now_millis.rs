//! `now_millis`: the clock the store stamps the metadata it sets itself with.

use std::time::{SystemTime, UNIX_EPOCH};

/// Milliseconds since the epoch, the `updated_at` `Store::set_metadata` takes; 0 for a clock set before the epoch.
/// An overlay stamps its pin and layer kind with it, and `Store::with_cold_build` its incomplete mark. Only the
/// stamp reads it: the pin and the layer kind are the values, never the time they were set.
pub(in crate::database) fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}
