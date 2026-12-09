//! `detach_progress_request`: stop pushing an explicit build's progress to one request whose wait has ended.

use super::service_state::ServiceState;

/// Takes `request` out of the requests job `job`'s progress is pushed to (`progress_requests`), and the job's entry
/// with it when no request is left. A job or request not attached is left as it is.
pub(super) fn detach_progress_request(state: &mut ServiceState, job: &str, request: u64) {
    let Some(requests) = state.progress_requests.get_mut(job) else {
        return;
    };
    requests.retain(|attached| *attached != request);
    if requests.is_empty() {
        state.progress_requests.remove(job);
    }
}
