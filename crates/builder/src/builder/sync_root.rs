//! `sync_root`: the `sync` request (the fork's `HolderSet.sync`).

use std::path::Path;
use std::time::Duration;

use super::await_job::await_job;
use super::hold_phase::HoldPhase;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use crate::JobKind;
use ::watch_sync::WatchSyncError;

/// How long the wait for an open sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

/// Syncs the held `root` as a `sync` job and returns how many files it added, changed or removed. Calls for one root
/// while its job waits share that job (the queue coalesces them). A hold still opening is waited for; a root another
/// process owns answers 0, since that process syncs it. Fails when the root is not held (or its open failed), when it
/// is released while the job waits, and with the job's own failure (`LockUnavailable` for contention).
pub(super) fn sync_root(shared: &ServiceShared, root: &str) -> Result<usize, WatchSyncError> {
    let key = root_key(Path::new(root));
    let not_held = || WatchSyncError::Failed(format!("{root} is not held by the index builder"));
    let mut state = shared.lock();
    let generation = loop {
        let Some(hold) = state.holds.get(&key).filter(|hold| !hold.closed) else {
            return Err(not_held());
        };
        match hold.phase {
            HoldPhase::Held => break hold.generation,
            HoldPhase::Foreign { .. } => return Ok(0),
            HoldPhase::Failed(_) => return Err(not_held()),
            HoldPhase::Opening if state.stopping => return Err(not_held()),
            HoldPhase::Opening => state = shared.wait(state, RECHECK),
        }
    };
    let id = state.queue.enqueue(JobKind::Sync, &key, &[]).map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    shared.notify();
    let abandon = |state: &super::service_state::ServiceState| {
        (!state.is_live(&key, generation)).then(|| format!("{root} was released by the index builder"))
    };
    let (_state, outcome) = await_job(shared, state, &id, &abandon);
    let result = outcome?.ok_or_else(|| WatchSyncError::Failed("the sync job gave no result".into()))?;
    Ok(result.added.len() + result.modified.len() + result.removed.len())
}
