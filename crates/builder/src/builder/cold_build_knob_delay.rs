//! `cold_build_knob_delay`: the cold build's test knob, read by name (4fdda779 cold-build.ts:145-157).

use std::time::Duration;

use super::cold_build_delay::cold_build_delay;

/// Test knob, read here only as in the fork (4fdda779 cold-build.ts:145-157): milliseconds a cold build waits with
/// `rebuild.pid` taken, before it builds, so gates can sample its locks or queue work behind it. Production never
/// sets it.
const COLD_BUILD_DELAY_ENV: &str = "CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS";

/// The knob's delay: its value, asked of `lookup` by name (the job passes `process_env` to `cold_build_knob_wait`,
/// which passes it on), read by `cold_build_delay`.
/// `None` when the knob gives no wait (unset, or not a finite positive number).
pub(super) fn cold_build_knob_delay(lookup: impl FnOnce(&str) -> Option<String>) -> Option<Duration> {
    cold_build_delay(lookup(COLD_BUILD_DELAY_ENV).as_deref())
}
