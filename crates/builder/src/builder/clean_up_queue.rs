//! `clean_up_queue`: run the queue cleanup seam under the service's state lock.

use super::service_shared::ServiceShared;
use ::watch_sync::WatchSyncError;

/// Serialize cleanup with queue operations and report a queue failure through the builder's request path.
pub(super) fn clean_up_queue(shared: &ServiceShared) -> Result<usize, WatchSyncError> {
    shared.lock().queue.clean_up().map_err(|error| WatchSyncError::Failed(error.to_string()))
}
