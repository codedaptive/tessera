//! `cold_build_knob_wait`: reads the cold build's test knob and waits its delay (4fdda779 cold-build.ts:145-157).

use super::cold_build_delay::cold_build_delay;
use super::cold_build_delay_wait::wait_cold_build_delay;
use super::service_shared::ServiceShared;

/// Test knob, read here only as in the fork (4fdda779 cold-build.ts:145-157): milliseconds a cold build waits with
/// `rebuild.pid` taken, before it builds, so gates can sample its locks or queue work behind it. Production never
/// sets it.
const COLD_BUILD_DELAY_ENV: &str = "CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS";

/// Reads the knob through `lookup` (the job passes the process environment) and waits its delay with
/// `wait_cold_build_delay`, `parking` passed through. `None` when the knob gives no wait (unset, or not a finite
/// positive number); `Some(true)` when a stop ended the wait, `Some(false)` when the delay ran out.
pub(super) fn cold_build_knob_wait(
    shared: &ServiceShared,
    lookup: impl FnOnce(&str) -> Option<String>,
    parking: impl FnMut(),
) -> Option<bool> {
    cold_build_delay(lookup(COLD_BUILD_DELAY_ENV).as_deref())
        .map(|delay| wait_cold_build_delay(shared, delay, parking))
}
