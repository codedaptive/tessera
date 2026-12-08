//! `sync_root`: the `sync` request (the fork's `HolderSet.sync`).

use std::path::Path;
use std::time::Duration;

use super::await_job::await_job;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::sync_hold::SyncHold;
use crate::JobKind;
use ::index::SyncResult;
use ::watch_sync::WatchSyncError;

/// How long the wait for an open sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

/// Syncs the held index of `root` in `folder` as a `sync` job and returns its `SyncResult`. Calls for one root while its job waits share
/// that job (the queue coalesces them). A hold still opening is waited for; a root another process owns answers
/// `None`, since that process syncs it. Fails with `NotHeld` when the builder does not hold the root
/// (absent, closed, its open failed, or still opening as the builder stops); with `Failed` when it is released
/// while the job waits or the queue refuses the job; and with the job's own failure (`LockUnavailable` for
/// contention).
pub(super) fn sync_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
) -> Result<Option<SyncResult>, WatchSyncError> {
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    let generation = loop {
        match SyncHold::of(state.holds.get(&key), state.stopping) {
            SyncHold::Sync { generation } => break generation,
            SyncHold::Foreign => return Ok(None),
            SyncHold::NotHeld => {
                return Err(WatchSyncError::NotHeld(format!("{root} is not held by the index builder")));
            }
            SyncHold::Wait => state = shared.wait(state, RECHECK),
        }
    };
    let id = state.queue.enqueue(JobKind::Sync, &key.root, key.folder.as_deref(), &[]).map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    shared.notify();
    let abandon = |state: &super::service_state::ServiceState| {
        (!state.is_live(&key, generation)).then(|| format!("{root} was released by the index builder"))
    };
    let (_state, outcome) = await_job(shared, state, &id, &abandon);
    outcome?.ok_or_else(|| WatchSyncError::Failed("the sync job gave no result".into())).map(Some)
}
