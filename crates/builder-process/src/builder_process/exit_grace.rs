//! `exit_grace`: the exit grace a builder process is configured with.

use std::time::Duration;

/// The fork's `DEFAULT_EXIT_GRACE_MS`: long enough for a sync or a small cold build to end, short enough that a
/// builder does not outlive its server for long.
const DEFAULT_EXIT_GRACE: Duration = Duration::from_secs(30);

/// The fork's `exitGraceMs` over the text of `CODEGRAPH_BUILDER_EXIT_GRACE_MS`: a non-negative whole number of
/// milliseconds; absent, blank or anything else is the 30 s default.
pub(super) fn exit_grace(raw: Option<&str>) -> Duration {
    match raw.map(str::trim) {
        Some(text) if !text.is_empty() => text.parse::<u64>().map_or(DEFAULT_EXIT_GRACE, Duration::from_millis),
        _ => DEFAULT_EXIT_GRACE,
    }
}
