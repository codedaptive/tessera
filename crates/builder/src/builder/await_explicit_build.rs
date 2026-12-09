//! `await_explicit_build`: run the cold build an `init` or `index` asked for under that folder's `writer.pid`, wait
//! for its result and write its `errors.log`. It needs the zone's real builder and index, so it has no sibling test:
//! proved, through `init_root` and `index_root`, in crates/tessera/tests/sync/builder_index_requests.rs by
//! zit_init_builds_a_new_root_and_answers_when_done, zit_index_rebuilds_a_held_root_and_answers_when_done,
//! zit_init_releases_named_folder_locks, zit_index_releases_named_folder_locks,
//! zit_init_holds_named_writer_during_build, zit_index_holds_named_writer_during_build, the zit_*_errors_log rows and
//! the zit_quiet_* rows.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::await_job_until::await_job_until;
use super::detach_progress_request::detach_progress_request;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::take_writer_in::take_writer_in;
use crate::folder::{index_folder, release_writer_lock_in};
use crate::JobKind;
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::index::{update_index_error_log, IndexResult};
use ::store::location::code_graph_dir_in;
use ::watch_sync::WatchSyncError;

/// Does around the `ColdBuild` job of `root`'s index in `key`'s folder what the CLI does around its own write
/// (cli-index run_init.rs:71-75 and run_index.rs:52-71), answering the build's `IndexResult`: a build that ran but
/// did not succeed still answers its result.
///
/// First, with no service lock held, `writer.pid` in that folder is taken (`take_writer_in`, mode `index` with
/// `rebuild_handed`, else `init`; this process's own record counts as taken: for `init` it is already this process's,
/// taken by `init_root` before it readied the root, and for `index` it is as `index_root` leaves it). Then the job
/// is queued as an explicit build, with request `request` attached to its progress in the same lock section
/// (`progress_requests`: the job pushes its kept reports to it while it runs), and waited for with no deadline; the
/// request is detached (`detach_progress_request`) as the wait ends, under the lock the wait gives back. The job runs
/// no cold-build admission
/// (`explicit_builds`): the builder takes any root it is asked for (spec rule 40), the server having refused an unsafe
/// root before asking unless `--force` overrode it (cli-index run_init.rs:37 and run_index.rs:35, as the fork does).
/// The job takes and frees `rebuild.pid` itself and leaves `key` in `building` for this waiter. A result the build
/// gave updates the folder's `errors.log` (`update_index_error_log`) unless `quiet`, as the CLI's `index --quiet`
/// leaves it alone; a log that cannot be written is `Failed` ("could not write the error log of <root>: <error>").
/// A job that gave no result answers the job's failure, with no log step.
///
/// The caller already holds `key` in `building` (`init_root` through `claim_init_root`, `index_root` through
/// `close_held_root`). With `rebuild_handed`, the caller also hands over a `rebuild.pid` of this process's, which the
/// job takes again on this process's own record. On every answer `writer.pid` is freed when it is this process's, then
/// `key` leaves `building` and that is announced; a `writer.pid` another process holds or that cannot be taken, and a
/// queue error (`Failed` with it), free a handed-over `rebuild.pid` before that. One exception: when the wait ends
/// because the service is stopping while the job is still queued or running, `writer.pid` and `building` are left as
/// they are, so no other writer or `ensure` opens a root whose build may still be writing.
pub(super) fn await_explicit_build(
    shared: &ServiceShared,
    root: &Path,
    key: HoldKey,
    rebuild_handed: bool,
    quiet: bool,
    request: u64,
) -> Result<IndexResult, WatchSyncError> {
    let folder = key.folder.as_deref();
    let mode = if rebuild_handed { "index" } else { "init" };
    if let Err(refusal) = take_writer_in(root, folder, mode) {
        return unbuilt(shared, root, &key, rebuild_handed, refusal);
    }
    let mut state = shared.lock();
    let id = match state.queue.enqueue(JobKind::ColdBuild, &key.root, folder, &[]) {
        Ok(id) => id,
        Err(e) => {
            drop(state);
            let failed = WatchSyncError::Failed(format!("could not queue the build of {}: {e}", key.root));
            return unbuilt(shared, root, &key, rebuild_handed, failed);
        }
    };
    state.explicit_builds.insert(key.clone());
    state.progress_requests.entry(id.clone()).or_default().push(request);
    shared.notify();
    let (mut state, outcome) = await_job_until(shared, state, &id, None, &|_| None);
    detach_progress_request(&mut state, &id, request);
    let built = state.builds.remove(&id);
    let unfinished = built.is_none() && job_unfinished(&state, &id);
    drop(state);
    let answer = match built {
        Some(result) if quiet => Ok(result),
        Some(result) => write_error_log(root, &key, &result).map(|()| result),
        None => Err(outcome
            .err()
            .unwrap_or_else(|| WatchSyncError::Failed(format!("the build of {} gave no result", key.root)))),
    };
    if unfinished {
        return answer;
    }
    finish(shared, root, &key, answer)
}

/// The answer of a build that never ran: a handed-over `rebuild.pid` is freed, then `finish`.
fn unbuilt(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
    rebuild_handed: bool,
    error: WatchSyncError,
) -> Result<IndexResult, WatchSyncError> {
    if rebuild_handed {
        release_writer_lock_in(root, key.folder.as_deref(), REBUILD_LOCK_FILE);
    }
    finish(shared, root, key, Err(error))
}

/// Frees `writer.pid` of `root` in `key`'s folder when it is this process's, takes `key` out of `building`, announces
/// it, and answers `answer`.
fn finish(
    shared: &ServiceShared,
    root: &Path,
    key: &HoldKey,
    answer: Result<IndexResult, WatchSyncError>,
) -> Result<IndexResult, WatchSyncError> {
    release_writer_lock_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
    shared.lock().building.remove(key);
    shared.notify();
    answer
}

/// Whether job `id` is still running or waiting in the queue (a wait the service's stop ended early).
fn job_unfinished(state: &ServiceState, id: &str) -> bool {
    state.queue.find_queued(|job| job.id == id).is_some()
}

/// Updates `errors.log` in the data folder of `root` in `key`'s folder with `result`, stamped now.
fn write_error_log(root: &Path, key: &HoldKey, result: &IndexResult) -> Result<(), WatchSyncError> {
    let data_dir = code_graph_dir_in(root, index_folder(key.folder.as_deref()).as_deref());
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0);
    update_index_error_log(&data_dir, result, now_ms)
        .map_err(|e| WatchSyncError::Failed(format!("could not write the error log of {}: {e}", key.root)))
}
