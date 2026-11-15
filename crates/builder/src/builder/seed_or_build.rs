//! `seed_or_build`: whether an `ensure` of a worktree with no index seeds it from a sibling (the fork's
//! `seedOrBuild`, worktree-lifecycle/seed.ts:1044-1107, its seed half).

use std::path::{Path, PathBuf};
use std::time::Instant;

use super::await_job_until::await_job_until;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::process_env::process_env;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::registry::copy_in_applies;
use crate::seed::sibling_indexes;
use crate::JobKind;
use ::repo_state::{git_worktree_root, list_git_worktrees, pick_nearest_indexed_sibling, GitCommitDistance, GitVcs};
use ::store::location::is_initialized;

/// Seeds the git worktree `path` is in from its nearest indexed sibling worktree, as a `Seed` job, and answers for
/// it; `None` when seeding does not apply (switched off, no sibling to copy, the copy-in path refused), so the
/// caller goes on to the cold build. The seed is waited for at most the open wait. One that finishes within it
/// answers `ready` once the worktree is held (there is no `seeded` kind: the fork's server reads `seeded` as `ready`,
/// client.ts:471), or `building` when a rebuild holds it; one still queued or running when the wait ends answers
/// `building`, as does a worktree whose seed or cold build is already under way. A seed that failed answers `none`,
/// naming the worktree unless another process gave it an index meanwhile (seed.ts:1080, 1091); the seed job logs
/// the failure, not this wait. With a sibling to copy, a cold build is never queued (seed.ts:1084-1090), and no
/// failed build is recorded, so the next call tries the copy again.
pub(super) fn seed_or_build(shared: &ServiceShared, path: &Path) -> Option<EnsureOutcome> {
    seed_or_build_from(shared, path, &process_env, &|path| nearest_source(shared, path))
}

/// `seed_or_build` with the environment (`env`) and the worktree-and-source lookup (`find`) given.
#[cfg(test)]
pub(super) fn seed_or_build_with(
    shared: &ServiceShared,
    path: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    find: &dyn Fn(&Path) -> Option<(PathBuf, PathBuf)>,
) -> Option<EnsureOutcome> {
    seed_or_build_from(shared, path, env, find)
}

fn seed_or_build_from(
    shared: &ServiceShared,
    path: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    find: &dyn Fn(&Path) -> Option<(PathBuf, PathBuf)>,
) -> Option<EnsureOutcome> {
    // The fork's kill switch (`seedingDisabled`, seed.ts:150-153), read per call so an operator can flip it live;
    // only `1` disables.
    if env("CODEGRAPH_NO_AUTO_SEED").as_deref() == Some("1") {
        return None;
    }
    let (worktree, source) = find(path)?;
    // The R-24 seam's call site: a folder registered over a base never takes the copy-in path.
    if !copy_in_applies(&shared.options.state_dir, &worktree) {
        return None;
    }
    Some(run_seed(shared, &worktree, &source))
}

/// The worktree `path` is in and the sibling worktree nearest it by commits with an index that may be seeded from.
/// The git calls are slow, so no service lock is held across them: each fence check takes it on its own.
fn nearest_source(shared: &ServiceShared, path: &Path) -> Option<(PathBuf, PathBuf)> {
    let vcs = GitVcs::default();
    let worktree = git_worktree_root(&vcs, path)?;
    let entries = list_git_worktrees(&vcs, &worktree)?;
    let siblings = sibling_indexes(&entries, &|root| shared.lock().fences.rebuild_held(root));
    let distance = GitCommitDistance { vcs: &vcs, dir: worktree.clone() };
    let source = pick_nearest_indexed_sibling(&worktree, &siblings, &distance)?;
    Some((worktree, source))
}

/// Queues `worktree`'s seed from `source` (also a job of `source`, so its removal waits for the copy) and waits for
/// it until the open wait, counted from the queueing, has passed: the fork's `runSeed` (builder/seed-host.ts:96-125).
fn run_seed(shared: &ServiceShared, worktree: &Path, source: &Path) -> EnsureOutcome {
    let key = root_key(worktree);
    let mut state = shared.lock();
    if state.building.contains(&key) {
        return EnsureOutcome::Building { root: key };
    }
    let also = [source.to_string_lossy().into_owned()];
    let id = match state.queue.enqueue_with_also_roots(JobKind::Seed, &key, &[], &also) {
        Ok(id) => id,
        Err(e) => {
            drop(state);
            shared.log(&format!("could not queue the seed of {key} from {}: {e}", source.display()));
            return EnsureOutcome::NoIndex { worktree: Some(key), unbuilt: None };
        }
    };
    state.building.insert(key.clone());
    shared.notify();
    let deadline = Instant::now() + shared.options.timing.open_wait;
    let (state, outcome) = await_job_until(shared, state, &id, Some(deadline), &|_| None);
    // A wait that ended at the deadline or a stop is a `Failed` too: a job still in the queue has not finished.
    let queue = state.queue.state();
    if queue.running.iter().chain(&queue.waiting).any(|job| job.id == id) {
        return EnsureOutcome::Building { root: key };
    }
    drop(state);
    match outcome {
        Ok(_) => match hold_root(shared, worktree) {
            HoldResult::Rebuilding => EnsureOutcome::Building { root: key },
            HoldResult::Held | HoldResult::Opening | HoldResult::Failed(_) => EnsureOutcome::Ready { root: key },
        },
        Err(_) => {
            let worktree = (!is_initialized(worktree)).then_some(key);
            EnsureOutcome::NoIndex { worktree, unbuilt: None }
        }
    }
}
