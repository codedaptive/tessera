//! `handle_request`: answer one request (the fork's `BuilderService.handle` and `dispatch`).

use std::path::Path;
use std::time::Duration;

use super::caught_up::caught_up;
use super::clean_up_queue::clean_up_queue;
use super::drain_root::drain_root;
use super::ensure_root::ensure_root;
use super::release_root::release_root;
use super::maintenance::run_maintenance;
use super::root_key::root_key;
use super::seed_worktree::seed_worktree;
use super::service_shared::ServiceShared;
use super::sync_root::sync_root;
use super::unfence_root::unfence_root;
use super::{require_absolute_root, BuilderReply, BuilderRequest, BuilderToServer, FenceKind};
use ::watch_sync::WatchSyncError;

/// How long a fence waiting out a discard sleeps between rechecks when nothing is announced: the end of every
/// discard is announced, so this only bounds a missed wake-up.
const RECHECK: Duration = Duration::from_secs(1);

/// Runs `request` and sends its one reply, whatever happens: `ensure` answers its `EnsureOutcome`, `seedWorktree`
/// its `SeedOutcome` (`seed_worktree`; a seed that failed is still an `ok` reply), `sync` `{ "filesChanged": n }`,
/// `cleanUpQueue` `{ "removed": n }`, `runMaintenance` its `MaintenanceReport`, and `caughtUp`, `release`, `fence`,
/// `drain` and `unfence` nothing. `fence`, `drain` and `unfence` refuse a relative root first (4fdda779
/// service.ts:121-126); `fence` then reads its kind, waits out a discard of the root's abandoned index, and takes
/// the lease under the service's lock, queueing nothing; `drain` waits for the root's jobs (`drain_root`);
/// `unfence` releases its lease at once (`unfence_root`). A failure is an `ok: false` reply with the message and its
/// error name (`LockUnavailableError` for contention, `NotHeldError` for a root the builder does not hold, else
/// `Error`). Blocks for as long as the request takes; `BuilderService::serve` runs each request on its own thread.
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
        BuilderRequest::Release { root, .. } => {
            release_root(shared, &root);
            Ok(None)
        }
        BuilderRequest::Fence { root, kind, .. } => fence(shared, &root, kind.as_ref()),
        BuilderRequest::Drain { root, .. } => require_absolute_root(&root)
            .map(|root| {
                drain_root(shared, root);
                None
            })
            .map_err(WatchSyncError::Failed),
        BuilderRequest::Unfence { root, .. } => require_absolute_root(&root)
            .map(|root| {
                unfence_root(shared, root);
                None
            })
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

/// A `fence` request: the root, then the kind, then the lease, whose cold-build check reads the running job. While
/// the root's abandoned index is being discarded (`discarding`) the fence waits, the lock released meanwhile, and
/// fails if the service stops during the wait: the discard holds the root's `rebuild.pid` under this process's pid,
/// which the lease would take as its own and the discard would then release.
fn fence(
    shared: &ServiceShared,
    root: &str,
    kind: Option<&serde_json::Value>,
) -> Result<Option<serde_json::Value>, WatchSyncError> {
    let root = require_absolute_root(root).map_err(WatchSyncError::Failed)?;
    let kind = FenceKind::parse(kind).map_err(WatchSyncError::Failed)?;
    let key = root_key(Path::new(root));
    let mut state = shared.lock();
    while state.discarding.contains(&key) {
        if state.stopping {
            return Err(WatchSyncError::Failed("the index builder is stopping".into()));
        }
        state = shared.wait(state, RECHECK);
    }
    let running = state.queue.state().running;
    state.fences.fence(root, kind, running.as_ref()).map_err(WatchSyncError::Failed)?;
    Ok(None)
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
