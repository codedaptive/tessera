//! `seed_job`: a `seed` job with the real seed, registration and common-dir lookup (4fdda779 seed-host.ts:96-125
//! `runSeed`).

use super::seed_job_with::seed_job_with;
use super::service_shared::ServiceShared;
use crate::registry::register_project;
use crate::seed::seed_from_sibling;
use crate::QueuedJob;
use ::repo_state::{git_common_dir, GitVcs};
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
/// Refuses before copying when the job names no source, or the source or the target is fenced for removal. Every
/// failure (a refusal, the seed's error, the registration's) is logged once, as "Could not seed {target} from
/// {source}: {message}" (with no source, the target and the message only), except a target that already has an
/// index (`SeedError::TargetTaken`), which the fork's caller does not log either (seed.ts:1080). That caller also
/// stays silent when the worktree has an index by the time the copy fails; this job logs that case. The job's
/// waiter logs nothing.
/// A failed seed is not remembered as a failed build. Whatever the outcome, the target stops counting as building.
pub(super) fn seed_job(shared: &ServiceShared, job: &QueuedJob) -> Result<(), WatchSyncError> {
    seed_job_with(
        shared,
        job,
        |source, target, store| seed_from_sibling(target, source, store),
        |target, options| register_project(&shared.options.state_dir, target, options).map(|_| ()),
        |target| git_common_dir(&GitVcs::default(), target),
    )
}
