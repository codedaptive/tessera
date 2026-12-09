//! `queued_job`: find the seed or cold build of one root and folder running or waiting in the builder queue.

use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use crate::JobKind;

/// The id of the `Seed` or `ColdBuild` job of `key` (its root and folder) running or waiting in the queue, if there is
/// one.
pub(super) fn queued_job(state: &ServiceState, key: &HoldKey) -> Option<String> {
    state
        .queue
        .find_queued(|job| {
            job.root == key.root && job.folder == key.folder && matches!(job.kind, JobKind::Seed | JobKind::ColdBuild)
        })
        .map(|job| job.id.clone())
}
