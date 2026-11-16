//! The housekeeping interval and the environment variable that sets it (fork 4fdda779 teardown.ts:131, :154,
//! :157-168).

use std::time::Duration;

/// `CODEGRAPH_HOUSEKEEPING_INTERVAL_MS`: milliseconds between the machine server's housekeeping passes; `0` runs
/// none. The fork's name, so a configuration that tunes CodeGraph tunes Tessera the same way.
pub const HOUSEKEEPING_INTERVAL_ENV: &str = "CODEGRAPH_HOUSEKEEPING_INTERVAL_MS";

/// Once a minute: often enough that an index removed under the server is let go of within about a minute.
const DEFAULT_INTERVAL: Duration = Duration::from_secs(60);

/// The fork's ceiling, setInterval's longest delay (about 24.8 days), kept so one value means the same interval in
/// both.
const MAX_INTERVAL_MS: f64 = 2_147_483_647.0;

/// The interval for a raw `CODEGRAPH_HOUSEKEEPING_INTERVAL_MS` value: unset, blank (after trimming), not a number,
/// not finite or negative gives the default 60 s; a fraction is floored to whole milliseconds and the result is
/// capped at 2147483647 ms; `0` is None, no housekeeping. As the fork's `resolveHousekeepingIntervalMs`.
pub fn housekeeping_interval(raw: Option<&str>) -> Option<Duration> {
    let Some(ms) = raw.and_then(|r| r.trim().parse::<f64>().ok()) else {
        return Some(DEFAULT_INTERVAL);
    };
    if !ms.is_finite() || ms < 0.0 {
        return Some(DEFAULT_INTERVAL);
    }
    let ms = ms.floor().min(MAX_INTERVAL_MS) as u64;
    (ms > 0).then(|| Duration::from_millis(ms))
}
