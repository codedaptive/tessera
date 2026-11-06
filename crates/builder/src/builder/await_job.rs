//! `await_job`: wait for one queued job's outcome.

use std::sync::MutexGuard;
use std::time::Duration;

use super::job_outcome::JobOutcome;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use ::watch_sync::WatchSyncError;

/// How long a waiter sleeps between rechecks when nothing is announced: every change is announced, so this only
/// bounds a missed wake-up.
const RECHECK: Duration = Duration::from_secs(1);

/// Waits, the lock released meanwhile, until job `id` has finished (its outcome), the service stops, or `abandon`
/// gives a reason to stop waiting (the hold the job was for was released): those two are a `Failed` with the
/// reason. Several callers may wait on one job (a coalesced sync); each gets the outcome. Takes the guard the
/// job was queued under, so the job cannot finish before the waiter is counted.
pub(super) fn await_job<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    id: &str,
    abandon: &dyn Fn(&ServiceState) -> Option<String>,
) -> (MutexGuard<'a, ServiceState>, JobOutcome) {
    *state.waiters.entry(id.to_string()).or_default() += 1;
    loop {
        let outcome = match state.outcomes.get(id) {
            Some(outcome) => Some(outcome.clone()),
            None if state.stopping => Some(Err(WatchSyncError::Failed("the index builder is stopping".into()))),
            None => abandon(&state).map(|why| Err(WatchSyncError::Failed(why))),
        };
        if let Some(outcome) = outcome {
            leave(&mut state, id);
            return (state, outcome);
        }
        state = shared.wait(state, RECHECK);
    }
}

/// One waiter of `id` is done; the last one drops the kept job and maintenance outcomes.
fn leave(state: &mut ServiceState, id: &str) {
    let Some(count) = state.waiters.get_mut(id) else { return };
    *count = count.saturating_sub(1);
    if *count == 0 {
        state.waiters.remove(id);
        state.outcomes.remove(id);
        state.maintenance.remove(id);
    }
}
