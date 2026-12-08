//! `queue_watch_sync`: a held root's watcher sync, as a queued job.

use std::sync::Weak;

use super::await_job::await_job;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use ::watcher::ChangeSet;
use crate::JobKind;
use ::index::SyncResult;
use ::watch_sync::WatchSyncError;

/// The `SyncRunner` body of a hold's `WatchSync`: queues a `watch-sync` job for `changes` (the paths it names, or
/// none for a full rescan) and waits for it, so the driver's retry, degrade and pending files work on the job's
/// outcome as on a sync of its own. Fails as released, without queuing, once the hold of `key` and `generation`
/// is released or the service is gone; a release while the job waits stops the wait the same way, so stopping the
/// watcher never waits behind the queue.
pub(super) fn queue_watch_sync(
    shared: &Weak<ServiceShared>,
    key: &HoldKey,
    generation: u64,
    changes: &ChangeSet,
) -> Result<SyncResult, WatchSyncError> {
    let released = || format!("{} was released by the index builder", key.root);
    let Some(shared) = shared.upgrade() else {
        return Err(WatchSyncError::Failed(released()));
    };
    let paths: Vec<String> = if changes.full_rescan {
        Vec::new()
    } else {
        let mut paths: Vec<String> =
            changes.added.iter().chain(&changes.changed).chain(&changes.removed).cloned().collect();
        paths.sort();
        paths.dedup();
        paths
    };
    let mut state = shared.lock();
    if !state.is_live(key, generation) {
        return Err(WatchSyncError::Failed(released()));
    }
    let id = state
        .queue
        .enqueue(JobKind::WatchSync, &key.root, key.folder.as_deref(), &paths)
        .map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    shared.notify();
    let abandon = |state: &super::service_state::ServiceState| (!state.is_live(key, generation)).then(released);
    let (_state, outcome) = await_job(&shared, state, &id, &abandon);
    outcome?.ok_or_else(|| WatchSyncError::Failed("the watch-sync job gave no result".into()))
}
