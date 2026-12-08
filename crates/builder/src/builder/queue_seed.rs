//! `queue_seed`: queue the seed of a worktree from a sibling worktree (the queueing half of the fork's `runSeed`,
//! builder/seed-host.ts:96-125).

use std::path::Path;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::JobKind;

/// Under the caller's lock (`state`), queues a `Seed` job of `key`'s root and folder that also reads `source` (its
/// index in the same folder; so the source's removal waits for the copy), counts `key` as building and announces the change; gives the job's id, or the queue
/// error as text. The caller keeps its guard, so it can wait for the job before the job can finish.
pub(super) fn queue_seed(
    shared: &ServiceShared,
    state: &mut ServiceState,
    key: &HoldKey,
    source: &Path,
) -> Result<String, String> {
    let also = [source.to_string_lossy().into_owned()];
    let id = state
        .queue
        .enqueue_with_also_roots(JobKind::Seed, &key.root, key.folder.as_deref(), &[], &also)
        .map_err(|e| e.to_string())?;
    state.building.insert(key.clone());
    shared.notify();
    Ok(id)
}
