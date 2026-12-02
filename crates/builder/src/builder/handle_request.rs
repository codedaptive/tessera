//! `handle_request`: answer one request (the fork's `BuilderService.handle` and `dispatch`).

use std::path::Path;

use super::caught_up::caught_up;
use super::clean_up_queue::clean_up_queue;
use super::ensure_root::ensure_root;
use super::register_root::register_root;
use super::release_root::release_root;
use super::maintenance::run_maintenance;
use super::seed_worktree::seed_worktree;
use super::service_shared::ServiceShared;
use super::sync_paths_root::sync_paths_root;
use super::sync_root::sync_root;
use super::{BuilderReply, BuilderRequest, BuilderToServer};
use ::watch_sync::WatchSyncError;

/// Runs `request` and sends its one reply, whatever happens: `ensure` answers its `EnsureOutcome`, `seedWorktree` its
/// `SeedOutcome` (`seed_worktree`; a seed that failed is still an `ok` reply), `sync` `{ "filesChanged": n }`,
/// `syncPaths` its `PathsSync` (`{ "accepted", "refused", "changed" }`), `cleanUpQueue` `{ "removed": n }`,
/// `runMaintenance` its `MaintenanceReport`, `register` the `RegisteredProject` record written (`register_root`), and `caughtUp` and `release` nothing. A failure is an `ok: false` reply
/// with the message and its error name (`LockUnavailableError` for contention, `NotHeldError` for a root the builder
/// does not hold, else `Error`). Blocks for as long as the request takes; `BuilderService::serve` runs each request
/// on its own thread.
pub(super) fn handle_request(shared: &ServiceShared, request: BuilderRequest) {
    let id = request.id();
    let result = match request {
        BuilderRequest::Ensure { project_path, .. } => {
            Ok(serde_json::to_value(ensure_root(shared, &project_path)).ok())
        }
        BuilderRequest::SeedWorktree { project_path, .. } => {
            Ok(serde_json::to_value(seed_worktree(shared, Path::new(&project_path))).ok())
        }
        BuilderRequest::CaughtUp { root, .. } => {
            caught_up(shared, &root);
            Ok(None)
        }
        BuilderRequest::Sync { root, .. } => {
            sync_root(shared, &root).map(|changed| Some(serde_json::json!({ "filesChanged": changed })))
        }
        BuilderRequest::SyncPaths { root, paths, .. } => {
            sync_paths_root(shared, &root, &paths).map(|answer| serde_json::to_value(answer).ok())
        }
        BuilderRequest::Release { root, .. } => {
            release_root(shared, &root);
            Ok(None)
        }
        BuilderRequest::CleanUpQueue { .. } => {
            clean_up_queue(shared).map(|n| Some(serde_json::json!({ "removed": n })))
        }
        BuilderRequest::RunMaintenance { .. } => {
            run_maintenance(shared).map(|report| Some(serde_json::json!(report)))
        }
        BuilderRequest::Register { root, base, kind, .. } => {
            register_root(shared, &root, &base, kind).map(|rec| serde_json::to_value(rec).ok())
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
                WatchSyncError::NotHeld(_) => "NotHeldError",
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
