//! `BuilderClientTimings`' default: the fork's values, but for the up wait.

use std::time::Duration;

use super::BuilderClientTimings;

/// How long a builder takes from its spawn to `ready` once its queue is free: the fork's allowance inside its 8 s up
/// wait (3 s beside its 5 s worst-case backoff).
const START_UP: Duration = Duration::from_secs(3);

/// How long a builder started after a crash waits for the dead builder's queue lease to lapse before it says
/// `ready`: QueueKit's lease TTL plus the 5 s margin `BuilderProcessOptions::new` gives `queue_busy_wait`.
const DEAD_LEASE_WAIT: Duration = Duration::from_secs(20);

impl Default for BuilderClientTimings {
    /// The fork's `RESTART_MIN_MS` 200 ms and `RESTART_MAX_MS` 5 s; `STABLE_RUN_MS` 10 s; `ENSURE_TIMEOUT_MS` 120 s;
    /// `STOP_WAIT_MS` 5 s. The up wait is the fork's sum (one worst-case backoff plus a builder's start-up, so a request
    /// during a restart is served by the new builder) with the dead builder's lease wait added, which the fork's
    /// builder does not have: 28 s where the fork waits 8 s.
    fn default() -> BuilderClientTimings {
        let restart_max = Duration::from_secs(5);
        BuilderClientTimings {
            restart_min: Duration::from_millis(200),
            restart_max,
            stable_run: Duration::from_secs(10),
            up_wait: restart_max + DEAD_LEASE_WAIT + START_UP,
            ensure_timeout: Duration::from_secs(120),
            stop_wait: Duration::from_secs(5),
        }
    }
}
