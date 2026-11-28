//! `cold_build_job`: the body of a `cold-build` job (4fdda779 seed-host.ts:75-83 for the admission and the fenced
//! root).

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::admit_cold_build::admit_cold_build;
use super::build_outcome::build_outcome;
use super::cold_build_delay_wait::wait_cold_build_delay;
use super::cold_build_knob_wait::cold_build_knob_wait;
use super::service_shared::ServiceShared;
use ::host_lock::writer::release_writer_lock;
use ::host_lock::writer::try_acquire_writer_lock;
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::store::location::database_path;
use ::index::build_project_index;
use ::index::COLD_BUILD_FILES_PER_BATCH;
use ::index::IndexOptions;
use ::index::IndexProgress;
use ::index::IndexResult;
use ::index::ProjectIndexError;
use ::watch_sync::WatchSyncError;

/// Matches `Store::open_writer`'s 30 s (`WRITER_BUSY_TIMEOUT_SECS` is store-private).
/// Failed cold builds are expensive and `failed_builds` permits retry only after restart.
/// Holds and sync batches keep the short `BuilderTimings::store_busy_timeout`; watch-sync retries
/// with backoff.
const COLD_BUILD_BUSY_TIMEOUT: Duration = Duration::from_secs(30);

/// Why a cold build of a fenced root fails: the fence's `rebuild.pid` names this pid, so the build would take it
/// again and its release at the end would end the lease under it.
const FENCED: &str = "the cold build was not started: an index rebuild holds the root";

/// The cold-build job: `job` over the service's environment lookup and its stop-aware wait.
pub(super) fn cold_build_job(shared: &ServiceShared, root: &str) -> Result<(), WatchSyncError> {
    job(
        shared,
        root,
        |name| (shared.options.env)(name),
        |delay| {
            wait_cold_build_delay(shared, delay, || {});
        },
        build_project_index,
    )
}

/// Builds the index of `root` from nothing (`compose`) with `rebuild.pid` taken in mode `cold-build`, so no other
/// process's hold opens the root while it is half written (this builder's own `ensure` answers `building` from its
/// `building` set until the job ends). With `rebuild.pid` taken it reads the delay knob through `lookup` and waits
/// any delay with `sleep`. Whatever the outcome the root stops counting as building; a failed build is remembered,
/// so `ensure` answers `none` for it until this builder restarts. Another live process holding `rebuild.pid` is
/// contention, not a failed build. Two refusals come before `rebuild.pid` is taken, and neither is a failed build,
/// since nothing was tried: first the admission applied when the job was queued (`admit_cold_build`), run again on
/// what the root names now with the service's home and as plain when `plain_cold_builds` held its key, which it
/// takes out (a root moved, a plain one now inside git, unsafe, sensitive or not a directory is not built); then a
/// root this service fenced (`FENCED`), the fence's record left as it is.
fn job<L, S, F>(shared: &ServiceShared, root: &str, lookup: L, sleep: S, compose: F) -> Result<(), WatchSyncError>
where
    L: FnOnce(&str) -> Option<String>,
    S: FnOnce(Duration),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    let path = Path::new(root);
    // `root` is the key the job was queued under, so this finds it even when the root now resolves elsewhere.
    let plain = shared.lock().plain_cold_builds.remove(root);
    // `Err` is a refusal: the build was not tried.
    let outcome = admit_cold_build(path, plain, shared.options.home.as_deref())
        .map_err(|refusal| format!("the cold build was not started: {}", refusal.reason))
        .and_then(|()| {
            build(shared, path, || cold_build_knob_wait(lookup, sleep), compose).ok_or_else(|| FENCED.into())
        });
    let mut state = shared.lock();
    // The queued key, not what the root resolves to now, so a root since swapped for a link stops counting as building.
    state.building.remove(root);
    if matches!(outcome, Ok(Err(WatchSyncError::Failed(_) | WatchSyncError::NotHeld(_)))) {
        state.failed_builds.insert(root.to_string());
    }
    drop(state);
    shared.notify();
    outcome.unwrap_or_else(|refusal| Err(WatchSyncError::Failed(refusal)))
}

/// Lets tests drive `job` with a fake knob lookup, sleep and build; its admission reads `shared`'s home.
#[cfg(test)]
pub(super) fn job_with<L, S, F>(shared: &ServiceShared, root: &str, lookup: L, sleep: S, compose: F) -> Result<(), WatchSyncError>
where
    L: FnOnce(&str) -> Option<String>,
    S: FnOnce(Duration),
    F: FnOnce(&Path, &Path, &IndexOptions<'_>, Duration, &mut dyn FnMut(&IndexProgress), Option<&AtomicBool>)
        -> Result<IndexResult, ProjectIndexError>,
{
    job(shared, root, lookup, sleep, compose)
}

/// Caller-owned rebuild lock around the shared store/search build composition; `None` when the service fenced the
/// root. The fence is checked and `rebuild.pid` taken under the service lock, so a fence cannot land between them.
/// Once `rebuild.pid` is taken and the service lock dropped, `wait` runs (it reads the knob and waits its delay, as
/// the fork reads and waits right after taking it, 4fdda779 cold-build.ts:117); a stop ends that wait and the build
/// then runs to its end as any running job does. A fenced root or a `rebuild.pid` not taken never reads the knob nor
/// waits. The job logs result warnings and failed-discard diagnostics, then classifies the engine's result; no
/// builder reply carries those warnings.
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
