//! `BuilderClientTimings`' default: the fork's values.

use std::time::Duration;

use super::BuilderClientTimings;

/// How long a builder takes from its spawn to `ready` once its queue is free: the fork's allowance inside its 8 s up
/// wait (3 s beside its 5 s worst-case backoff).
const START_UP: Duration = Duration::from_secs(3);

impl Default for BuilderClientTimings {
    /// The fork's `RESTART_MIN_MS` 200 ms and `RESTART_MAX_MS` 5 s; `STABLE_RUN_MS` 10 s; `ENSURE_TIMEOUT_MS` 120 s;
    /// `STOP_WAIT_MS` 5 s. The up wait is its sum of one worst-case backoff and a builder's start-up: 8 s.
    /// A dead builder's lease can age during the restart backoff; after the new process starts, it retries a busy
    /// queue for up to `queue_busy_wait` (4 s). The 8 s wait is not a guarantee that every restart completes in time.
    fn default() -> BuilderClientTimings {
        let restart_max = Duration::from_secs(5);
        BuilderClientTimings {
            restart_min: Duration::from_millis(200),
            restart_max,
            stable_run: Duration::from_secs(10),
            up_wait: restart_max + START_UP,
            ensure_timeout: Duration::from_secs(120),
            stop_wait: Duration::from_secs(5),
        }
    }
}
