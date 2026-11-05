//! `handle_request`: answer one request (the fork's `BuilderService.handle` and `dispatch`).

use super::caught_up::caught_up;
use super::clean_up_queue::clean_up_queue;
use super::ensure_root::ensure_root;
use super::release_root::release_root;
use super::maintenance::run_maintenance;
use super::service_shared::ServiceShared;
use super::sync_root::sync_root;
use super::drain_root::drain_root;
use super::unfence_root::unfence_root;
use super::require_absolute_root;
use super::{BuilderReply, BuilderRequest, BuilderToServer, FenceKind};
use crate::sync::WatchSyncError;

/// Runs `request` and sends its one reply, whatever happens: `ensure` answers its `EnsureOutcome`, `sync`
/// `{ "filesChanged": n }`, `cleanUpQueue` `{ "removed": n }`, `runMaintenance` its `MaintenanceReport`, and
/// `caughtUp`, `release`, `fence`, `unfence` and `drain` nothing.
/// A failure is an `ok: false` reply with the message and
/// the fork's error name (`LockUnavailableError` for contention, else `Error`). Blocks for as long as the request
/// takes; `BuilderService::serve` runs each request on its own thread.
pub(super) fn handle_request(shared: &ServiceShared, request: BuilderRequest) {
    let id = request.id();
    let result = match request {
        BuilderRequest::Ensure { project_path, .. } => {
            Ok(serde_json::to_value(ensure_root(shared, &project_path)).ok())
        }
        BuilderRequest::CaughtUp { root, .. } => {
            caught_up(shared, &root);
            Ok(None)
        }
        BuilderRequest::Sync { root, .. } => {
            sync_root(shared, &root).map(|changed| Some(serde_json::json!({ "filesChanged": changed })))
        }
        BuilderRequest::Release { root, .. } => {
            release_root(shared, &root);
            Ok(None)
        }
        // IPC roots are validated before kind or state checks (4fdda779 service.ts:121-126).
        BuilderRequest::Fence { root, kind, .. } => require_absolute_root(&root)
            .and_then(|root| {
                let kind = FenceKind::parse(kind.as_ref())?;
                let mut state = shared.lock();
                let running = state.queue.state().running;
                let result = state.fences.fence(root, kind, running.as_ref());
                shared.notify();
                result
            })
            .map(|()| None)
            .map_err(WatchSyncError::Failed),
        BuilderRequest::Unfence { root, .. } => require_absolute_root(&root)
            .map(|root| { unfence_root(shared, root); None })
            .map_err(WatchSyncError::Failed),
        BuilderRequest::Drain { root, .. } => require_absolute_root(&root)
            .map(|root| { drain_root(shared, root); None })
            .map_err(WatchSyncError::Failed),
        BuilderRequest::CleanUpQueue { .. } => {
            clean_up_queue(shared).map(|n| Some(serde_json::json!({ "removed": n })))
        }
        BuilderRequest::RunMaintenance { .. } => {
            run_maintenance(shared).map(|report| Some(serde_json::json!(report)))
        }
    };
    (shared.options.send)(&BuilderToServer::Reply(reply(id, result)));
}

/// The reply for request `id`.
pub(super) fn reply(id: u64, result: Result<Option<serde_json::Value>, WatchSyncError>) -> BuilderReply {
    match result {
        Ok(result) => BuilderReply { id, ok: true, result, error: None, error_name: None },
        Err(error) => {
            let name = match error {
                WatchSyncError::LockUnavailable(_) => "LockUnavailableError",
                WatchSyncError::Failed(_) => "Error",
            };
            BuilderReply {
                id,
                ok: false,
                result: None,
                error: Some(error.message().to_string()),
                error_name: Some(name.to_string()),
            }
        }
    }
}
