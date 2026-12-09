//! `await_job`: wait for one queued job's outcome.

use std::sync::MutexGuard;

use super::await_job_until::await_job_until;
use super::job_outcome::JobOutcome;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;

/// `await_job_until` with no deadline: waits until job `id` has finished (following each retry the queue gives it, to
/// the outcome of the last one), the service stops, or `abandon` gives a reason to stop waiting.
pub(super) fn await_job<'a>(
    shared: &'a ServiceShared,
    state: MutexGuard<'a, ServiceState>,
    id: &str,
    abandon: &dyn Fn(&ServiceState) -> Option<String>,
) -> (MutexGuard<'a, ServiceState>, JobOutcome) {
    await_job_until(shared, state, id, None, abandon)
}
