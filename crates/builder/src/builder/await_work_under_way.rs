//! `await_work_under_way`: wait for the work under way on one root and folder (`building`), as `init` and
//! `seedWorktree` do before they answer, answering an `UnderWayEnd`.

use std::sync::MutexGuard;
use std::time::Duration;

use super::await_job_until::await_job_until;
use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::under_way_end::UnderWayEnd;

/// How long the wait sleeps between rechecks when nothing is announced: every removal from `building` is announced,
/// so this only bounds a missed wake-up.
const RECHECK: Duration = Duration::from_secs(1);

/// Waits, the lock released meanwhile, for the work under way on `key`. A `Seed` or `ColdBuild` job of `key` running
/// or waiting (`queued_job`) is waited for to its end (`await_job_until`, with no deadline, registered while the lock
/// still shows the job, so its outcome is kept): `JobEnded`. While `key` is in `building` with no such job (a discard,
/// close or removal under way, or an `init` readying it before its build is queued) it waits for the next announcement
/// and looks again. `key` out of `building` with nothing queued is `NothingQueued`; a stop meanwhile is `Stopping`
/// (a stop during the wait for a job ends it as `JobEnded` with the stop's `Failed` as the `outcome`).
/// The queue is looked at first, then `building`, then the stop.
pub(super) fn await_work_under_way<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    key: &HoldKey,
) -> UnderWayEnd<'a> {
    loop {
        if let Some(id) = queued_job(&state, key) {
            let (state, outcome) = await_job_until(shared, state, &id, None, &|_| None);
            return UnderWayEnd::JobEnded { state, id, outcome };
        }
        if !state.building.contains(key) {
            return UnderWayEnd::NothingQueued;
        }
        if state.stopping {
            return UnderWayEnd::Stopping;
        }
        state = shared.wait(state, RECHECK);
    }
}
