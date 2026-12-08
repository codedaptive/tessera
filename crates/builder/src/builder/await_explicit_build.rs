//! `await_explicit_build`: queue the cold build an `init` or `index` asked for and wait for its result.
//! It needs the zone's real builder and index, so it has no sibling test: proved, through `init_root` and
//! `index_root`, by zit_init_builds_a_new_root_and_answers_when_done and
//! zit_index_rebuilds_a_held_root_and_answers_when_done in crates/tessera/tests/sync/builder_index_requests.rs.

use std::path::Path;

use super::await_job_until::await_job_until;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::folder::release_writer_lock_in;
use crate::JobKind;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::index::IndexResult;
use ::watch_sync::WatchSyncError;

/// Queues the `ColdBuild` job of `root`'s index in `key`'s folder (its key `key`) as an explicit build and waits for it with no deadline,
/// answering the build's `IndexResult`: a build that ran but did not succeed still answers its result. The job runs
/// no cold-build admission (`explicit_builds`): the builder takes any root it is asked for (spec rule 40), the server
/// having refused an unsafe root before asking unless `--force` overrode it (cli-index run_init.rs:37 and
/// run_index.rs:35, as the fork does). The job owns `building` and frees `rebuild.pid` when it ends.
///
/// The caller already holds `key` in `building` (`init_root` through `claim_init_root`, `index_root` through
/// `close_held_root`). With `rebuild_handed`, the caller also hands over the `rebuild.pid` of this process's it took
/// (the job takes it again on this process's own record, as `rehold_root`'s cold build does). A job that gave no
/// result (refused to run, contention, a store error, the service stopping) answers the job's failure. A queue error
/// is `Failed` with it: with `rebuild_handed`, `rebuild.pid` is freed first; then `key` leaves `building` and that is
/// announced, so no caller sees the root out of `building` while this process's `rebuild.pid` stands.
pub(super) fn await_explicit_build(
    shared: &ServiceShared,
    root: &Path,
    key: HoldKey,
    rebuild_handed: bool,
) -> Result<IndexResult, WatchSyncError> {
    let mut state = shared.lock();
    let id = match state.queue.enqueue(JobKind::ColdBuild, &key.root, key.folder.as_deref(), &[]) {
        Ok(id) => id,
        Err(e) => {
            drop(state);
            if rebuild_handed {
                release_writer_lock_in(root, key.folder.as_deref(), REBUILD_LOCK_FILE);
            }
            shared.lock().building.remove(&key);
            shared.notify();
            return Err(WatchSyncError::Failed(format!("could not queue the build of {}: {e}", key.root)));
        }
    };
    state.explicit_builds.insert(key.clone());
    shared.notify();
    let (mut state, outcome) = await_job_until(shared, state, &id, None, &|_| None);
    match state.builds.remove(&id) {
        Some(result) => Ok(result),
        None => Err(outcome
            .err()
            .unwrap_or_else(|| WatchSyncError::Failed(format!("the build of {} gave no result", key.root)))),
    }
}
