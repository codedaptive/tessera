//! `cold_build_job`: the body of a `cold-build` job (4fdda779 seed-host.ts:81-83 for the fenced root).

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::build_outcome::build_outcome;
use super::cold_build_delay::cold_build_delay;
use super::cold_build_delay_wait::wait_cold_build_delay;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use ::host_lock::writer::release_writer_lock;
use ::host_lock::writer::try_acquire_writer_lock;
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::store::location::database_path;
use ::index::build_project_index;
use ::index::IndexOptions;
use ::index::IndexProgress;
use ::index::IndexResult;
use ::index::ProjectIndexError;
use ::watch_sync::WatchSyncError;

/// File bundles per store transaction in a cold build: the store's advised bound for a bulk load
/// (`docs/lanes/store.md`, "Bulk load": 166 s down to 40 s at 200k nodes). Syncs keep one file per transaction, so
/// a reader never waits long behind an edit.
pub(super) const COLD_BUILD_FILES_PER_BATCH: usize = 200;

/// Matches `Store::open_writer`'s 30 s (`WRITER_BUSY_TIMEOUT_SECS` is store-private).
/// Failed cold builds are expensive and `failed_builds` permits retry only after restart.
/// Holds and sync batches keep the short `BuilderTimings::store_busy_timeout`; watch-sync retries
/// with backoff.
const COLD_BUILD_BUSY_TIMEOUT: Duration = Duration::from_secs(30);

/// Why a cold build of a fenced root fails: the fence's `rebuild.pid` names this pid, so the build would take it
/// again and its release at the end would end the lease under it.
const FENCED: &str = "the cold build was not started: an index rebuild holds the root";

/// Test knob, read here only as in the fork (4fdda779 cold-build.ts:145-157): milliseconds a cold build waits with
/// `rebuild.pid` taken, before it builds, so gates can sample its locks or queue work behind it. Production never
/// sets it.
const COLD_BUILD_DELAY_ENV: &str = "CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS";

/// Builds the index of `root` from nothing (`build_project_index`) with `rebuild.pid` taken in mode `cold-build`, so
/// no other process's hold opens the root while it is half written (this builder's own `ensure` answers `building`
/// from its `building` set until the job ends). Whatever the outcome the root stops counting as building; a build
/// that failed is remembered, so `ensure` answers `none` for it until this builder restarts. Another live process
/// holding `rebuild.pid` is contention, not a failed build. A root this service fenced is refused (`FENCED`) before
/// `rebuild.pid` is taken, the fence's own record left as it is; nothing was tried, so it is not a failed build.
pub(super) fn cold_build_job(shared: &ServiceShared, root: &str) -> Result<(), WatchSyncError> {
    let path = Path::new(root);
    let delay = cold_build_delay(std::env::var(COLD_BUILD_DELAY_ENV).ok().as_deref());
    let wait = || {
        if let Some(delay) = delay {
            wait_cold_build_delay(shared, delay, || {});
        }
    };
    let outcome = build(shared, path, wait, build_project_index);
    let mut state = shared.lock();
    let key = root_key(path);
    state.building.remove(&key);
    if matches!(outcome, Some(Err(WatchSyncError::Failed(_)))) {
        state.failed_builds.insert(key);
    }
    drop(state);
    shared.notify();
    outcome.unwrap_or_else(|| Err(WatchSyncError::Failed(FENCED.into())))
}

/// Lets tests observe what the cold build hands the shared composition, with no knob wait.
#[cfg(test)]
pub(super) fn build_with<F>(shared: &ServiceShared, root: &Path, compose: F) -> Result<(), WatchSyncError>
where
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    build_with_wait(shared, root, || {}, compose)
}

/// Lets tests observe when the knob wait runs; the job passes a closure that runs `wait_cold_build_delay` only when
/// the knob is set, and `build_project_index`.
#[cfg(test)]
pub(super) fn build_with_wait<W, F>(shared: &ServiceShared, root: &Path, wait: W, compose: F) -> Result<(), WatchSyncError>
where
    W: FnOnce(),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    build(shared, root, wait, compose).unwrap_or_else(|| Err(WatchSyncError::Failed(FENCED.into())))
}

/// Caller-owned rebuild lock around the shared store/search build composition; `None` when the service fenced the
/// root. The fence is checked and `rebuild.pid` taken under the service lock, so a fence cannot land between them.
/// Once `rebuild.pid` is taken and the service lock dropped, `wait` runs (the knob's delay, as the fork waits right
/// after taking it, 4fdda779 cold-build.ts:117); a stop ends that wait and the build then runs to its end as any
/// running job does. A fenced root or a `rebuild.pid` not taken never waits. The job logs result warnings and
/// failed-discard diagnostics, then classifies the engine's result; no builder reply carries those warnings.
fn build<W, F>(shared: &ServiceShared, root: &Path, wait: W, compose: F) -> Option<Result<(), WatchSyncError>>
where
    W: FnOnce(),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    let state = shared.lock();
    if state.fences.is_fenced(root) {
        return None;
    }
    let acquired = try_acquire_writer_lock(root, "cold-build", REBUILD_LOCK_FILE);
    drop(state);
    match acquired {
        Ok(WriterAcquire::Acquired { .. }) => {}
        Ok(WriterAcquire::Taken { .. }) => {
            return Some(Err(WatchSyncError::LockUnavailable("another process holds rebuild.pid".into())));
        }
        Err(e) => return Some(Err(WatchSyncError::Failed(format!("could not take rebuild.pid: {e}")))),
    }
    wait();
    // Pin store/search placement for the shared build; the server lock APIs still resolve from `root`.
    let db_path = database_path(root);
    let options = IndexOptions {
        files_per_batch: COLD_BUILD_FILES_PER_BATCH,
        ..IndexOptions::default()
    };
    let built = compose(
        root,
        &db_path,
        &options,
        COLD_BUILD_BUSY_TIMEOUT,
        &mut |_| {},
        None,
    );
    if let Err(error) = &built {
        error
            .warnings
            .iter()
            .for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
    }
    release_writer_lock(root, REBUILD_LOCK_FILE);
    if let Ok(result) = &built {
        result
            .warnings
            .iter()
            .for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
    }
    Some(build_outcome(built.map_err(|error| error.error)))
}
