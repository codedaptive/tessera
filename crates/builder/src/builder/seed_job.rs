//! `seed_job`: the body of a `seed` job (4fdda779 seed-host.ts:114-148 `runSeed`; seed.ts:1145-1168 for the
//! registration that follows the copy).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::root_key::root_key;
use super::service_shared::ServiceShared;
use crate::registry::{register_project, RegisterOptions};
use crate::seed::{seed_from_sibling, SeedError, SeedMethod, SeedResult};
use crate::QueuedJob;
use ::repo_state::{git_common_dir, GitVcs};
use ::store::Store;
use ::watch_sync::WatchSyncError;

/// Seeds the job's root (the target) from the first of its `also_roots` (the source) with `seed_from_sibling`,
/// then registers the target as seeded, with its git common dir and the seed's nonce, in the project registry
/// under the service's state dir. Runs on the job runner only: `seed_from_sibling` relies on the runner being the
/// one thread of the builder that takes `writer.pid`.
///
/// The source's open store is passed only when this builder holds the source as its owner and the hold is not
/// being released: then this process has the source's `writer.pid`, which the seed could not take itself, and the
/// release of that hold waits for this job (`release_root`), so the store stays open for the whole copy
/// (seed_from_sibling.rs:36-39). Otherwise the seed fences the source on its own.
///
/// Refuses before copying when the job names no source, or the source or the target is fenced for removal. A seed
/// that fails is logged; it is not remembered as a failed build. Whatever the outcome, the target stops counting
/// as building.
pub(super) fn seed_job(shared: &ServiceShared, job: &QueuedJob) -> Result<(), WatchSyncError> {
    run(
        shared,
        job,
        |source, target, store| seed_from_sibling(target, source, store),
        |target, options| register_project(&shared.options.state_dir, target, options).map(|_| ()),
        |target| git_common_dir(&GitVcs::default(), target),
    )
}

/// Lets tests drive the job with a fake seed (given source, target and the source store), registration and
/// common-dir lookup.
#[cfg(test)]
pub(super) fn seed_job_with<S, R, C>(
    shared: &ServiceShared,
    job: &QueuedJob,
    seed: S,
    register: R,
    common_dir: C,
) -> Result<(), WatchSyncError>
where
    S: FnOnce(&Path, &Path, Option<&Store>) -> Result<SeedResult, SeedError>,
    R: FnOnce(&Path, &RegisterOptions) -> std::io::Result<()>,
    C: FnOnce(&Path) -> Option<PathBuf>,
{
    run(shared, job, seed, register, common_dir)
}

/// The job's outcome, then the target leaves `building` and the change is announced.
fn run<S, R, C>(shared: &ServiceShared, job: &QueuedJob, seed: S, register: R, common_dir: C) -> Result<(), WatchSyncError>
where
    S: FnOnce(&Path, &Path, Option<&Store>) -> Result<SeedResult, SeedError>,
    R: FnOnce(&Path, &RegisterOptions) -> std::io::Result<()>,
    C: FnOnce(&Path) -> Option<PathBuf>,
{
    let outcome = seed_and_register(shared, job, seed, register, common_dir);
    shared.lock().building.remove(&root_key(Path::new(&job.root)));
    shared.notify();
    outcome
}

fn seed_and_register<S, R, C>(
    shared: &ServiceShared,
    job: &QueuedJob,
    seed: S,
    register: R,
    common_dir: C,
) -> Result<(), WatchSyncError>
where
    S: FnOnce(&Path, &Path, Option<&Store>) -> Result<SeedResult, SeedError>,
    R: FnOnce(&Path, &RegisterOptions) -> std::io::Result<()>,
    C: FnOnce(&Path) -> Option<PathBuf>,
{
    let source = job
        .also_roots
        .first()
        .ok_or_else(|| WatchSyncError::Failed("a seed job names no source".into()))?;
    let store = source_store(shared, source, &job.root)?;
    let target = Path::new(&job.root);
    let seeded = seed(Path::new(source), target, store.as_deref()).map_err(|e| {
        shared.log(&format!("Could not seed {} from {source}: {e}", job.root));
        WatchSyncError::Failed(e.to_string())
    })?;
    let options = RegisterOptions {
        seeded: true,
        common_dir: common_dir(target).map(|dir| dir.to_string_lossy().into_owned()),
        seed_nonce: Some(seeded.nonce),
    };
    register(target, &options).map_err(|e| {
        WatchSyncError::Failed(format!("registering the seeded index of {}: {e}", job.root))
    })?;
    let method = match seeded.method {
        SeedMethod::Clone => "clone",
        SeedMethod::Copy => "copy",
    };
    shared.log(&format!("Seeded the index of {} from {source} ({method}).", job.root));
    Ok(())
}

/// Under the service lock: refuses a source or target fenced for removal, else the source's store when this
/// builder owns an open hold of it.
fn source_store(shared: &ServiceShared, source: &str, target: &str) -> Result<Option<Arc<Store>>, WatchSyncError> {
    let state = shared.lock();
    state.fences.refuse_if_removing(source).map_err(WatchSyncError::Failed)?;
    state.fences.refuse_if_removing(target).map_err(WatchSyncError::Failed)?;
    Ok(state
        .holds
        .get(&root_key(Path::new(source)))
        .filter(|hold| hold.owner && !hold.closed)
        .and_then(|hold| hold.store.clone()))
}
