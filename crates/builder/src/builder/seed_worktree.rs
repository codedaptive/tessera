//! `seed_worktree`: the `seedWorktree` request, an explicit seed of a worktree from its nearest indexed sibling
//! worktree (the fork's `seedWorktreeNow`, worktree-lifecycle/seed.ts:934-981).

use std::path::Path;
use std::sync::MutexGuard;
use std::time::Duration;

use super::await_job_until::await_job_until;
use super::nearest_source::nearest_source;
use super::queue_seed::queue_seed;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{SeedOutcome, REBUILD_IN_PROGRESS_MESSAGE};
use crate::registry::copy_in_applies;
use ::repo_state::{git_worktree_root, GitVcs};
use ::shared::git::canonical_path;
use ::store::location::is_initialized;

/// How long the wait for a seed or build already under way sleeps between rechecks when nothing is announced: every
/// change of `building` is announced, so this only bounds a missed wake-up.
const RECHECK: Duration = Duration::from_secs(1);

/// Seeds the folder `path` names from its nearest indexed sibling worktree and answers how that went (seed.ts:934-981).
/// The root is the git worktree `path` is in (canonical), or the path itself outside git; a path that is not a
/// folder (a file, or nothing) is `NoSibling`, as the fork answers `not-git` for a path in no worktree that has no
/// index (seed.ts:938). A root whose seed or cold build is already under way here (`building`) is waited for, the
/// lock released meanwhile, and answers `AlreadyIndexed` when that gave it an index, else `Failed` (also when the
/// service stops during the wait). Otherwise a root a rebuild holds is `Failed` with `REBUILD_IN_PROGRESS_MESSAGE`,
/// whether or not it has an index (seed.ts:959-963 checks the rebuild first); a root with an index is
/// `AlreadyIndexed`; one outside git, refused the copy-in path, or with no sibling `nearest_source` picks is
/// `NoSibling`. Else a `Seed` job is queued (`queue_seed`, its error logged and `Failed`)
/// and waited for with no deadline: done is `Seeded`; failed is `AlreadyIndexed` when the root has an index anyway
/// (another process indexed it, the seed's `TargetTaken`), else `Failed` with the job's message.
///
/// The request is explicit, so `CODEGRAPH_NO_AUTO_SEED` is not read; a cold build is never queued and the seeded
/// root is not held here (an `ensure` holds a root). No lock is held across the git calls.
pub(super) fn seed_worktree(shared: &ServiceShared, path: &Path) -> SeedOutcome {
    let path = canonical_path(path);
    if !path.is_dir() {
        return SeedOutcome::NoSibling;
    }
    let worktree = git_worktree_root(&GitVcs::default(), &path);
    let root = worktree.clone().unwrap_or(path);
    let key = root_key(&root);
    let state = shared.lock();
    if state.building.contains(&key) {
        return await_under_way(shared, state, &root, key);
    }
    if state.fences.rebuild_held(&root) {
        return SeedOutcome::Failed { message: REBUILD_IN_PROGRESS_MESSAGE.into() };
    }
    drop(state);
    if is_initialized(&root) {
        return SeedOutcome::AlreadyIndexed { root: key };
    }
    if worktree.is_none() || !copy_in_applies(&shared.options.state_dir, &root) {
        return SeedOutcome::NoSibling;
    }
    match nearest_source(shared, &root) {
        Some((_, source)) => seed_from(shared, &root, key, &source),
        None => SeedOutcome::NoSibling,
    }
}

/// Queues the seed of `root` from `source` and waits for it, unless a seed or cold build of `root` was queued while
/// the lock was released: then that one is waited for instead.
fn seed_from(shared: &ServiceShared, root: &Path, key: String, source: &Path) -> SeedOutcome {
    let mut state = shared.lock();
    if state.building.contains(&key) {
        return await_under_way(shared, state, root, key);
    }
    let id = match queue_seed(shared, &mut state, &key, source) {
        Ok(id) => id,
        Err(message) => {
            drop(state);
            shared.log(&format!("could not queue the seed of {key} from {}: {message}", source.display()));
            return SeedOutcome::Failed { message };
        }
    };
    let (state, outcome) = await_job_until(shared, state, &id, None, &|_| None);
    drop(state);
    match outcome {
        Ok(_) => SeedOutcome::Seeded { root: key },
        Err(_) if is_initialized(root) => SeedOutcome::AlreadyIndexed { root: key },
        Err(e) => SeedOutcome::Failed { message: e.message().to_string() },
    }
}

/// Waits, the lock released meanwhile, until `key` no longer counts as building, then answers by whether `root`
/// has an index; a stop during the wait is `Failed`.
fn await_under_way(shared: &ServiceShared, mut state: MutexGuard<'_, ServiceState>, root: &Path, key: String) -> SeedOutcome {
    while state.building.contains(&key) {
        if state.stopping {
            return SeedOutcome::Failed { message: "the index builder is stopping".into() };
        }
        state = shared.wait(state, RECHECK);
    }
    drop(state);
    if is_initialized(root) {
        return SeedOutcome::AlreadyIndexed { root: key };
    }
    SeedOutcome::Failed { message: format!("the seed or build of {key} under way gave no index") }
}
