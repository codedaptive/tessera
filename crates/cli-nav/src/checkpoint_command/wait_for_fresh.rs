//! `wait_for_fresh`: sync until nothing is pending or the bound passes (fork 4fdda779 checkpoint.ts:332-376,
//! waitForFreshTracked).

use super::{fresh_outcome::FreshOutcome, fresh_sync_failure::FreshSyncFailure, sync_race::SyncRace};
use std::time::Duration;

/// Measures, then while files are pending (an unmeasured count included) races a sync against the time left.
/// A contended lock, or a sync that leaves files pending, sleeps `poll_ms` (never past the deadline) and goes
/// again. A failed sync ends the wait with its error ("sync failed" when it has no text); a sync still running at
/// the bound ends it timed out, with its receiver in `settled`. A `timeout_ms` of 0 measures once and runs no sync.
/// Time comes only from `clock_ms` and passes only through `sleep_ms`.
pub(crate) fn wait_for_fresh(
    measure: &mut dyn FnMut() -> Option<usize>,
    race: &mut dyn FnMut(Duration) -> SyncRace,
    timeout_ms: u64,
    poll_ms: u64,
    clock_ms: &dyn Fn() -> u64,
    sleep_ms: &mut dyn FnMut(u64),
) -> FreshOutcome {
    let start = clock_ms();
    let deadline = start.saturating_add(timeout_ms);
    let done = |pending: Option<usize>, timed_out: bool, sync_error: Option<String>, settled| FreshOutcome {
        pending,
        waited_ms: clock_ms().saturating_sub(start),
        timed_out,
        sync_error,
        settled,
    };
    let mut pending = measure();
    if timeout_ms == 0 {
        return done(pending, pending != Some(0), None, None);
    }
    loop {
        if pending == Some(0) {
            return done(pending, false, None, None);
        }
        let remaining = deadline.saturating_sub(clock_ms());
        if remaining == 0 {
            return done(pending, true, None, None);
        }
        match race(Duration::from_millis(remaining)) {
            SyncRace::StillRunning(settled) => return done(measure(), true, None, Some(settled)),
            SyncRace::Done(Err(FreshSyncFailure::Failed(message))) => {
                let message = if message.is_empty() { "sync failed".to_string() } else { message };
                return done(measure(), false, Some(message), None);
            }
            SyncRace::Done(Ok(()) | Err(FreshSyncFailure::LockContended)) => pending = measure(),
        }
        if pending != Some(0) {
            sleep_ms(poll_ms.min(deadline.saturating_sub(clock_ms())));
        }
    }
}
