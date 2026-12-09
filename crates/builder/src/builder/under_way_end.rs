//! `UnderWayEnd`: how `await_work_under_way` ended. A plain answer type with no behaviour, so it has no sibling test.

use std::sync::MutexGuard;

use super::job_outcome::JobOutcome;
use super::service_state::ServiceState;

/// How the wait for the work under way on a key ended.
pub(super) enum UnderWayEnd<'a> {
    /// The `Seed` or `ColdBuild` job `id` of the key was waited for to its end: its `outcome`, and the lock the wait
    /// gave back (`state`), with this waiter already counted out of `waiters`.
    JobEnded { state: MutexGuard<'a, ServiceState>, id: String, outcome: JobOutcome },
    /// The key left `building` with no such job queued; the lock is released.
    NothingQueued,
    /// The service is stopping; the lock is released.
    Stopping,
}
