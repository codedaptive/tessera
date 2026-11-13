//! The current time as the fork writes it into the registry (`new Date().toISOString()`).

use std::time::{SystemTime, UNIX_EPOCH};

/// Now, UTC, as `YYYY-MM-DDTHH:MM:SS.mmmZ`. A clock before the epoch reads as the epoch.
pub(super) fn now_iso() -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    shared::iso_utc::iso_utc(ms)
}
