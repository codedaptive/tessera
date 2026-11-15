//! `raced_fresh_wait`: tool-support's bounded fresh wait with each sync raced against the time left (fork 4fdda779
//! src/extensions/host/fresh/checkpoint.ts:332-376, waitForFreshTracked).

use super::{fresh_outcome::FreshOutcome, fresh_sync_failure::FreshSyncFailure, sync_race::SyncRace};
use ::server_core::protocol::FreshSyncError;
use ::tool_support::checkpoint::wait_for_fresh;
use std::cell::Cell;
use std::time::Duration;

/// Runs `::tool_support::checkpoint::wait_for_fresh` with each sync raced against the time left before the wait's
/// own deadline (its first clock reading plus `timeout_ms`). A contended lock, or a sync that leaves files pending,
/// sleeps `poll_ms` and goes again; a failed sync ends the wait with its error ("sync failed" when it has no text);
/// a sync still running at the bound ends it timed out, with its receiver in `settled`. A `timeout_ms` of 0
/// measures once and runs no sync. Time comes only from `clock_ms` and passes only through `sleep_ms`.
/// The one behaviour that differs from waitForFreshTracked: a sync whose answer comes at or after the deadline ends
/// the wait timed out, its error dropped (tool-support wait_for_fresh.rs:46-48).
pub(crate) fn raced_fresh_wait(
    measure: &mut dyn FnMut() -> Option<usize>,
    race: &mut dyn FnMut(Duration) -> SyncRace,
    timeout_ms: u64,
    poll_ms: u64,
    clock_ms: &dyn Fn() -> u64,
    sleep_ms: &mut dyn FnMut(u64),
) -> FreshOutcome {
    let deadline = Cell::new(None);
    let mut settled = None;
    let wait = wait_for_fresh(
        measure,
        Some(&mut || {
            let left = deadline.get().map_or(0, |deadline: u64| deadline.saturating_sub(clock_ms()));
            match race(Duration::from_millis(left)) {
                SyncRace::Done(Ok(())) => Ok(0),
                SyncRace::Done(Err(FreshSyncFailure::LockContended)) => {
                    Err(FreshSyncError::LockContended(String::new()))
                }
                SyncRace::Done(Err(FreshSyncFailure::Failed(message))) => Err(FreshSyncError::Failed(message)),
                // The race gave up at the deadline, so the wait sees the bound passed and ends timed out.
                SyncRace::StillRunning(receiver) => {
                    settled = Some(receiver);
                    Ok(0)
                }
            }
        }),
        timeout_ms,
        poll_ms,
        &|| {
            let now = clock_ms();
            if deadline.get().is_none() {
                deadline.set(Some(now.saturating_add(timeout_ms)));
            }
            now
        },
        sleep_ms,
    );
    FreshOutcome {
        pending: wait.pending,
        waited_ms: wait.waited_ms,
        timed_out: wait.timed_out,
        sync_error: wait.sync_error,
        settled,
    }
}
