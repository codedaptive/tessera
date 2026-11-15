//! `seed_job_with`: the body of a `seed` job with the seed, registration and common-dir lookup given (4fdda779
//! seed-host.ts:96-125 `runSeed`; seed.ts:1073 for the registration that follows the copy).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::root_key::root_key;
use super::service_shared::ServiceShared;
use crate::registry::RegisterOptions;
use crate::seed::{SeedError, SeedMethod, SeedResult};
use crate::QueuedJob;
use ::store::Store;
use ::watch_sync::WatchSyncError;

/// Runs the `seed` job as `seed_job` describes and returns its outcome; then the target leaves `building` and the
/// change is announced. `seed_job` passes the real seed, registration and common-dir lookup; tests pass fakes.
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
    let Some(source) = job.also_roots.first() else {
        return Err(failed(shared, &job.root, "a seed job names no source".into()));
    };
    let target = Path::new(&job.root);
    let failed_from = |message: String| failed(shared, &format!("{} from {source}", job.root), message);
    let store = source_store(shared, source, &job.root).map_err(failed_from)?;
    let seeded = seed(Path::new(source), target, store.as_deref()).map_err(|e| match e {
        SeedError::TargetTaken(_) => WatchSyncError::Failed(e.to_string()),
        e => failed_from(e.to_string()),
    })?;
    let options = RegisterOptions {
        seeded: true,
        common_dir: common_dir(target).map(|dir| dir.to_string_lossy().into_owned()),
        seed_nonce: Some(seeded.nonce),
    };
    register(target, &options)
        .map_err(|e| failed_from(format!("registering the seeded index of {}: {e}", job.root)))?;
    let method = match seeded.method {
        SeedMethod::Clone => "clone",
        SeedMethod::Copy => "copy",
    };
    shared.log(&format!("Seeded the index of {} from {source} ({method}).", job.root));
    Ok(())
}

/// Logs "Could not seed {what}: {message}" and gives the job's `Failed`.
fn failed(shared: &ServiceShared, what: &str, message: String) -> WatchSyncError {
    shared.log(&format!("Could not seed {what}: {message}"));
    WatchSyncError::Failed(message)
}

/// Under the service lock: refuses a source or target fenced for removal, else the source's store when this
/// builder owns an open hold of it.
fn source_store(shared: &ServiceShared, source: &str, target: &str) -> Result<Option<Arc<Store>>, String> {
    let state = shared.lock();
    state.fences.refuse_if_removing(source)?;
    state.fences.refuse_if_removing(target)?;
    Ok(state
        .holds
        .get(&root_key(Path::new(source)))
        .filter(|hold| hold.owner && !hold.closed)
        .and_then(|hold| hold.store.clone()))
}
