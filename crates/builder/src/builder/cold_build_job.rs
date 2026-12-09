//! `cold_build_job`: the body of a `cold-build` job (4fdda779 seed-host.ts:75-83 for the admission).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use super::admit_cold_build::admit_cold_build;
use super::build_outcome::build_outcome;
use super::cold_build_delay_wait::wait_cold_build_delay;
use super::cold_build_knob_wait::cold_build_knob_wait;
use super::hold_key::HoldKey;
use super::panic_message::panic_message;
use super::progress_thinning::ProgressThinning;
use super::push_build_progress::push_build_progress;
use super::service_shared::ServiceShared;
use crate::folder::{index_folder, release_writer_lock_in, try_acquire_writer_lock_in};
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::git::canonical_path;
use ::store::location::database_path_in;
use ::index::build_project_index;
use ::index::COLD_BUILD_FILES_PER_BATCH;
use ::index::IndexOptions;
use ::index::IndexProgress;
use ::index::IndexResult;
use ::index::ProjectIndexError;
use ::watch_sync::WatchSyncError;
use ::watcher::project_index::project_scan_config_in;

/// Matches `Store::open_writer`'s 30 s (`WRITER_BUSY_TIMEOUT_SECS` is store-private).
/// Failed cold builds are expensive and `failed_builds` permits retry only after restart.
/// Holds and sync batches keep the short `BuilderTimings::store_busy_timeout`; watch-sync retries
/// with backoff.
const COLD_BUILD_BUSY_TIMEOUT: Duration = Duration::from_secs(30);

/// The cold-build job `id` of `root`'s index in `folder` (the job's): `job` over the service's environment lookup and
/// its stop-aware wait.
pub(super) fn cold_build_job(
    shared: &ServiceShared,
    id: &str,
    root: &str,
    folder: Option<&str>,
) -> Result<(), WatchSyncError> {
    job(
        shared,
        id,
        HoldKey { root: root.to_string(), folder: folder.map(str::to_owned) },
        |name| (shared.options.env)(name),
        |delay| {
            wait_cold_build_delay(shared, delay, || {});
        },
        build_project_index,
    )
}

/// Builds the index of `key`'s root in `key`'s folder from nothing (`compose`) with that folder's `rebuild.pid` taken
/// in mode `cold-build`, so no other process's hold opens the root while it is half written (this builder's own
/// `ensure` answers `building` from its `building` set). With `rebuild.pid` taken it reads the delay knob through
/// `lookup` and waits any delay with `sleep`. Whatever the outcome the root stops counting as building when the job
/// ends, except after an explicit build (below), whose key stays in `building` for its waiter (`await_explicit_build`)
/// to take out after its `errors.log` step and its release of `writer.pid`, so no `ensure` of this builder holds the
/// root, and shares that `writer.pid`, in between. A failed build is remembered, so `ensure` answers `none` for it
/// until this builder restarts; a build that panics frees `rebuild.pid` and is a failed build. Another live process
/// holding `rebuild.pid` is contention, not a failed build. Unless the build is an explicit one (below), one refusal
/// comes before `rebuild.pid` is taken, and it is not a failed build, since nothing was tried: the admission applied
/// when the job was queued (`admit_cold_build`), run again on what the root names now with the service's home and as
/// plain when `plain_cold_builds` held its key, which it takes out (a root moved, a plain one now inside git, unsafe,
/// sensitive or not a directory is not built). A refusal of a root that still resolves to itself also frees a
/// `rebuild.pid` of this process's there (one its caller handed over, as `rehold_root` does), so nothing reports a
/// rebuild of a root nobody is building. A build an explicit `init` or `index` queued (its key in `explicit_builds`,
/// taken out here) pushes its kept progress reports to the requests attached to it (`build`) and runs no admission: the builder takes any root it is asked for (spec rule 40), the server having
/// refused an unsafe one before asking unless `--force` overrode it (cli-index run_init.rs:37 and run_index.rs:35, as
/// the fork does).
fn job<L, S, F>(
    shared: &ServiceShared,
    id: &str,
    key: HoldKey,
    lookup: L,
    sleep: S,
    compose: F,
) -> Result<(), WatchSyncError>
where
    L: FnOnce(&str) -> Option<String>,
    S: FnOnce(Duration),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    let path = Path::new(&key.root);
    let folder = key.folder.as_deref();
    // `key` is the one the job was queued under, so this finds it even when the root now resolves elsewhere.
    let (plain, explicit) = {
        let mut state = shared.lock();
        (state.plain_cold_builds.remove(&key), state.explicit_builds.remove(&key))
    };
    let admitted = if explicit { Ok(()) } else { admit_cold_build(path, plain, shared.options.home.as_deref()) };
    // `Err` is a refusal: the build was not tried. A `rebuild.pid` of this process's that a caller handed over is freed
    // before the root leaves `building`; not through a root now resolving elsewhere, whose lock is another root's.
    let outcome = admitted
        .map_err(|refusal| {
            if canonical_path(path) == path {
                release_writer_lock_in(path, folder, REBUILD_LOCK_FILE);
            }
            format!("the cold build was not started: {}", refusal.reason)
        })
        .map(|()| build(shared, explicit.then_some(id), path, folder, || cold_build_knob_wait(lookup, sleep), compose));
    let mut state = shared.lock();
    // The queued key, not what the root resolves to now, so a root since swapped for a link stops counting as building.
    // An explicit build's key is its waiter's to take out.
    if !explicit {
        state.building.remove(&key);
    }
    if matches!(outcome, Ok(Err(WatchSyncError::Failed(_) | WatchSyncError::NotHeld(_)))) {
        state.failed_builds.insert(key);
    }
    drop(state);
    shared.notify();
    outcome.unwrap_or_else(|refusal| Err(WatchSyncError::Failed(refusal)))
}

/// Lets tests drive `job` of the default folder with a fake knob lookup, sleep and build; its admission reads
/// `shared`'s home.
#[cfg(test)]
pub(super) fn job_with<L, S, F>(
    shared: &ServiceShared,
    id: &str,
    root: &str,
    lookup: L,
    sleep: S,
    compose: F,
) -> Result<(), WatchSyncError>
where
    L: FnOnce(&str) -> Option<String>,
    S: FnOnce(Duration),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    job(shared, id, HoldKey { root: root.to_string(), folder: None }, lookup, sleep, compose)
}

/// Caller-owned rebuild lock around the shared store/search build composition, all in the index folder `folder`
/// (None: the default folder; a named one also scans with `project_scan_config_in`, so the walk skips that folder).
/// `rebuild.pid` is taken with no service lock held: no other work of this builder takes it while the root is in
/// `building`. Once it is taken, `wait` runs (it reads the knob and waits its delay, as the fork reads and waits right
/// after taking it, 4fdda779 cold-build.ts:117);
/// a stop ends that wait and the build then goes on as any running job does (it gets the stop's grace to end, then
/// is left held). A `rebuild.pid` not taken never reads the knob nor waits. When taking it fails (an error, not
/// another process's live record), a `rebuild.pid` of this process's at a root that still resolves to itself (one a
/// caller handed over, as `index_root` does) is freed before the job fails; another process's record is never freed.
/// The job logs result warnings and failed-discard diagnostics, then classifies the engine's result. For an explicit
/// build (`explicit`, its job id) a result the engine returned, a success or not, is kept in `builds` under that id
/// while the job has a waiter, for the `init` or `index` that answers with it (`await_explicit_build`). Other builds
/// keep none, so a waiter that never takes a result leaves nothing behind. While an explicit build runs, each progress
/// report `ProgressThinning` keeps (one per build) is pushed to the requests attached to job `explicit`
/// (`push_build_progress`), from this job's thread, so each reaches the wire before the reply its waiter sends after
/// the job ends; other builds report to nothing. A `compose` that panics frees `rebuild.pid`, keeps no result and
/// fails the build with the panic's message.
fn build<W, F>(
    shared: &ServiceShared,
    explicit: Option<&str>,
    root: &Path,
    folder: Option<&str>,
    wait: W,
    compose: F,
) -> Result<(), WatchSyncError>
where
    W: FnOnce(),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    match try_acquire_writer_lock_in(root, folder, "cold-build", REBUILD_LOCK_FILE) {
        Ok(WriterAcquire::Acquired { .. }) => {}
        Ok(WriterAcquire::Taken { .. }) => {
            return Err(WatchSyncError::LockUnavailable("another process holds rebuild.pid".into()));
        }
        Err(e) => {
            if canonical_path(root) == root {
                release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
            }
            return Err(WatchSyncError::Failed(format!("could not take rebuild.pid: {e}")));
        }
    }
    wait();
    // Pin store/search placement for the shared build in the same folder as its lock files (`lock_path_in`).
    let db_path = database_path_in(root, index_folder(folder).as_deref());
    let options = IndexOptions {
        files_per_batch: COLD_BUILD_FILES_PER_BATCH,
        scan: folder.map(|name| project_scan_config_in(root, name)),
        ..IndexOptions::default()
    };
    // Unwinding past `compose` is safe to assert: after a panic only `root` and `folder` are read, which it borrows
    // shared and cannot change.
    let mut thinning = ProgressThinning::default();
    let mut report = |progress: &IndexProgress| {
        if let Some(id) = explicit {
            if thinning.keep(progress, Instant::now()) {
                push_build_progress(shared, id, progress);
            }
        }
    };
    let composed = AssertUnwindSafe(|| compose(root, &db_path, &options, COLD_BUILD_BUSY_TIMEOUT, &mut report, None));
    let built = match catch_unwind(composed) {
        Ok(built) => built,
        Err(payload) => {
            release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
            return Err(WatchSyncError::Failed(format!(
                "the cold build of {} panicked: {}",
                root.display(),
                panic_message(payload.as_ref())
            )));
        }
    };
    if let Err(error) = &built {
        error
            .warnings
            .iter()
            .for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
    }
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    if let Ok(result) = &built {
        result
            .warnings
            .iter()
            .for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
        if let Some(id) = explicit {
            let mut state = shared.lock();
            if state.waiters.contains_key(id) {
                state.builds.insert(id.to_string(), result.clone());
            }
        }
    }
    build_outcome(built.map_err(|error| error.error))
}
