//! `BuilderTimings`' default: the fork's settings.

use std::time::Duration;

use super::BuilderTimings;

impl Default for BuilderTimings {
    /// The fork's service comments: open wait 10 s (its `CODEGRAPH_BUILDER_ENSURE_WAIT_MS` default), so a call does
    /// not hang behind a cold build; recover wait 10 s, since a longer recovery leaves reads slower, never wrong; own
    /// retry 1 s, so a takeover follows the other writer's exit quickly; poll 250 ms, how often watcher state is read
    /// for the freshness pushes.
    fn default() -> BuilderTimings {
        BuilderTimings {
            open_wait: Duration::from_secs(10),
            recover_wait: Duration::from_secs(10),
            own_retry: Duration::from_secs(1),
            poll: Duration::from_millis(250),
        }
    }
}
