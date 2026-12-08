//! `init_root`: the `init` request, building the index of a root that has none and answering when it is done.
//! It needs the zone's real builder and index, so it has no sibling test: proved in
//! crates/tessera/tests/sync/builder_index_requests.rs by zit_init_builds_a_new_root_and_answers_when_done,
//! zit_init_makes_the_folder_and_its_gitignore, zit_init_on_an_initialized_root_answers_already_initialized,
//! zit_init_rebuilds_a_database_left_without_its_schema, zit_init_leaves_a_database_that_is_not_an_index_untouched,
//! zit_init_releases_named_folder_locks, zit_init_holds_named_writer_during_build, zit_init_refuses_foreign_rebuild,
//! zit_init_writes_errors_log and zit_init_removes_clean_errors_log.

use std::io::ErrorKind;
use std::path::Path;
use std::sync::MutexGuard;
use std::time::Duration;

use super::await_explicit_build::await_explicit_build;
use super::await_job_until::await_job_until;
use super::claim_init_root::claim_init_root;
use super::hold_key::HoldKey;
use super::init_claim::InitClaim;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{InitAnswer, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::index_folder;
use crate::JobKind;
use ::index::discard_project_index;
use ::shared::git::canonical_path;
use ::store::location::{create_directory_in, database_path_in, has_schemaless_db_in, is_initialized_in};
use ::watch_sync::WatchSyncError;

/// How long the wait for work under way sleeps between rechecks when nothing is announced: every removal from
/// `building` is announced, so this only bounds a missed wake-up.
const RECHECK: Duration = Duration::from_secs(1);

/// Builds the index of `root` (canonical) in the index folder `folder` (None: the default folder; the key, the lock
/// files, the data folder and the build below are all that folder's) and answers `Built` with the build's answer,
/// whether or not the build succeeded, and `schemaless_rebuilt` from `ready_root`, or `AlreadyInitialized` when the
/// root has an index: that is checked first, so an indexed root is never put into `building` and an `ensure`
/// meanwhile answers as for any indexed root. Otherwise the root is claimed (`claim_init_root`), so from then on no
/// `ensure` can queue a cold build of it. A root whose work is under way here (`building`) is waited for
/// (`await_under_way`) and then answered by whether it has an index. A root another process's rebuild holds is
/// `LockUnavailable` with `REBUILD_IN_PROGRESS_MESSAGE`. A claimed root is readied
/// (`ready_root`: a database file there that is not an index and not left without its schema is `Failed`, with
/// nothing touched); any answer it gives takes the key out of `building` and announces it. Then the build is an
/// explicit one (`await_explicit_build`) with the key already in `building`: it takes `writer.pid` only now, after
/// the data folder is made, holds it through the build and the `errors.log` step, and frees it. No cold-build
/// admission runs, as the builder takes any root it is asked for (spec rule 40), the server having refused an unsafe
/// root before asking unless `--force` overrode it (cli-index run_init.rs:37, as the fork does). The root is not held
/// afterwards; the next `ensure` holds it.
pub(super) fn init_root(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<InitAnswer, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    if initialized(&root, &key) {
        return Ok(InitAnswer::AlreadyInitialized { root: key.root });
    }
    match claim_init_root(shared, &root, &key) {
        InitClaim::UnderWay => return await_under_way(shared, shared.lock(), &root, key),
        InitClaim::RebuildHeld => return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into())),
        InitClaim::Claimed => {}
    }
    let schemaless_rebuilt = match ready_root(shared, &root, &key) {
        Ok(discarded) => discarded,
        Err(answer) => {
            shared.lock().building.remove(&key);
            shared.notify();
            return answer;
        }
    };
    let result = await_explicit_build(shared, &root, key, false, false)?;
    Ok(InitAnswer::Built { build: (&result).into(), schemaless_rebuilt })
}

/// Readies the claimed `root` (its key `key`, whose folder every path below is in) for its build, answering whether
/// it discarded a database file left without its schema (`init_root`'s `schemaless_rebuilt`), or gives the answer
/// `init` ends with instead (`Err`):
/// `AlreadyInitialized` when the root has an index (checked again under the claim, for one made meanwhile). A
/// database file that is neither an index nor left without its schema (`has_schemaless_db`: zero-length or no
/// schema) is `Failed`, naming its path, with nothing touched: no folder made, nothing discarded. Otherwise the data
/// folder and its gitignore are made (`create_directory_in`, whose `AlreadyExists` for an index made meanwhile is
/// `AlreadyInitialized` too), and a database file left without its schema (by an interrupted init) is discarded, so
/// the root builds as a new one. Unlike the fork, which adds its schema in place, this deletes and rebuilds the file,
/// because the Kit's open keeps a table already there under one of our names without checking its layout
/// (persistence_kit sqlite.rs:660-661, 2090-2104). The fork's warning line is kept (4fdda779
/// src/bin/codegraph.ts:771-773); its probe is src/directory.ts:221-229. That discard is
/// init's own, not `--force`'s: SPEC rule 40 (docs/SPEC-codegraph-server-2026-10-30.md:168) has `--force` discard
/// nothing. A failed make or discard is `Failed`.
fn ready_root(shared: &ServiceShared, root: &Path, key: &HoldKey) -> Result<bool, Result<InitAnswer, WatchSyncError>> {
    let already = || Err(Ok(InitAnswer::AlreadyInitialized { root: key.root.clone() }));
    if initialized(root, key) {
        return already();
    }
    let data_folder = index_folder(key.folder.as_deref());
    let data_folder = data_folder.as_deref();
    let db_path = database_path_in(root, data_folder);
    if db_path.is_file() && !has_schemaless_db_in(root, data_folder) {
        if initialized(root, key) {
            return already();
        }
        return Err(Err(WatchSyncError::Failed(format!(
            "{} is not a CodeGraph index; init left it untouched",
            db_path.display()
        ))));
    }
    let key = &key.root;
    match create_directory_in(root, data_folder) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return already(),
        Err(e) => return Err(Err(WatchSyncError::Failed(format!("could not create the index folder of {key}: {e}")))),
        Ok(()) => {}
    }
    if !db_path.is_file() {
        return Ok(false);
    }
    match discard_project_index(&db_path) {
        Ok(Some(warning)) => shared.log(&format!("{key}: {warning}")),
        Ok(None) => {}
        Err(e) => return Err(Err(WatchSyncError::Failed(format!("could not discard the database of {key}: {e}")))),
    }
    Ok(true)
}

/// Waits, the lock released meanwhile, for the work under way on `key`: the `Seed` or `ColdBuild` job of `key`
/// running or waiting is waited for to its end, and, while `key` is in `building` with no such job (an index being
/// closed, removed or discarded, or an `init` readying it, before its build is queued), the next
/// announcement. Then `AlreadyInitialized` when `root` has an index, else `Failed` with the job's message or "the
/// build under way ended with no index"; a stop meanwhile is `Failed`. The last waiter of an explicit build drops
/// the result its own waiter did not take.
fn await_under_way(
    shared: &ServiceShared,
    mut state: MutexGuard<'_, ServiceState>,
    root: &Path,
    key: HoldKey,
) -> Result<InitAnswer, WatchSyncError> {
    let mut failure = None;
    loop {
        if let Some(id) = queued_job(&state, &key) {
            let (mut done, outcome) = await_job_until(shared, state, &id, None, &|_| None);
            if !done.waiters.contains_key(&id) {
                done.builds.remove(&id);
            }
            failure = outcome.err().map(|e| e.message().to_string());
            break;
        }
        if !state.building.contains(&key) {
            drop(state);
            break;
        }
        if state.stopping {
            return Err(WatchSyncError::Failed("the index builder is stopping".into()));
        }
        state = shared.wait(state, RECHECK);
    }
    if initialized(root, &key) {
        return Ok(InitAnswer::AlreadyInitialized { root: key.root });
    }
    Err(WatchSyncError::Failed(failure.unwrap_or_else(|| "the build under way ended with no index".into())))
}

/// The id of the `Seed` or `ColdBuild` job of `key` (its root and folder) running or waiting in the queue, if there is
/// one.
fn queued_job(state: &ServiceState, key: &HoldKey) -> Option<String> {
    let queue = state.queue.state();
    queue
        .running
        .into_iter()
        .chain(queue.waiting)
        .find(|job| {
            job.root == key.root && job.folder == key.folder && matches!(job.kind, JobKind::Seed | JobKind::ColdBuild)
        })
        .map(|job| job.id)
}

/// Whether `root` has an index in `key`'s folder (`is_initialized_in`).
fn initialized(root: &Path, key: &HoldKey) -> bool {
    is_initialized_in(root, index_folder(key.folder.as_deref()).as_deref())
}
