//! `cold_build_knob_wait`: the cold build's knob wait: reads the test knob through a lookup and hands its delay to a
//! wait (4fdda779 cold-build.ts:145-157).

use std::time::Duration;

use super::cold_build_knob_delay::cold_build_knob_delay;

/// Asks `lookup` for the knob (the job passes the service's `env`; tests a fake), and calls `wait` once with its
/// delay when the knob gives one, never otherwise.
pub(super) fn cold_build_knob_wait(lookup: impl FnOnce(&str) -> Option<String>, wait: impl FnOnce(Duration)) {
    if let Some(delay) = cold_build_knob_delay(lookup) {
        wait(delay);
    }
}
