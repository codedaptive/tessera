//! `retry_lock`: a short bounded retry for taking a lock.

use std::time::Duration;

/// Call `attempt` up to `attempts` times, calling `sleep(delay)` between two tries but not after the last, and
/// return the first `Some` (the fork's `acquireWithRetry`, seed.ts:421-439). A writer holds `writer.pid` across
/// one job, so past a few tries the holder is busy and the caller gives up rather than wait.
pub fn retry_lock<T>(
    attempts: u32,
    delay: Duration,
    attempt: &mut dyn FnMut() -> Option<T>,
    sleep: &mut dyn FnMut(Duration),
) -> Option<T> {
    for n in 0..attempts {
        if let Some(taken) = attempt() {
            return Some(taken);
        }
        if n + 1 < attempts {
            sleep(delay);
        }
    }
    None
}
