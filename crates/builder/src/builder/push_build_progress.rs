//! `push_build_progress`: send one progress report of an explicit build to every request attached to it.

use super::service_shared::ServiceShared;
use super::{BuilderPush, BuilderToServer};
use ::index::IndexProgress;

/// Sends `progress` of job `job` as a `progress` push to each request attached to the job (`progress_requests`), in
/// the order they attached; a job with no request attached sends nothing. The requests are read under the service
/// lock and sent with it released, so a slow send holds up no other work.
pub(super) fn push_build_progress(shared: &ServiceShared, job: &str, progress: &IndexProgress) {
    let requests = shared.lock().progress_requests.get(job).cloned().unwrap_or_default();
    for request in requests {
        (shared.options.send)(&BuilderToServer::Push(BuilderPush::Progress { request, progress: progress.into() }));
    }
}
