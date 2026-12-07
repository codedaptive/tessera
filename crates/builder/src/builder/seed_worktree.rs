//! `seed_worktree`: the `seedWorktree` request, an explicit seed of a worktree from its nearest indexed sibling
//! worktree. The fork at pin 4fdda779 has no such request: an `ensure` there seeds through `seedOrBuild`
//! (`worktree-lifecycle/seed.ts:1044-1107`).

use std::path::Path;
use std::sync::MutexGuard;
use std::time::Duration;

use super::await_job_until::await_job_until;
use super::discard_abandoned_root::discard_abandoned_root;
use super::hold_root::hold_root;
use super::nearest_source::nearest_source;
use super::queue_seed::queue_seed;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{SeedOutcome, REBUILD_IN_PROGRESS_MESSAGE};
use crate::registry::copy_in_applies;
use crate::JobKind;
use crate::seed::is_abandoned_index;
use ::host_lock::writer::is_rebuild_in_progress;
use ::repo_state::{git_worktree_root, GitVcs};
use ::shared::git::canonical_path;
use ::shared::sensitive_path::validate_project_path_with_home;
use ::store::location::is_initialized;

/// How long the wait for a discard under way sleeps between rechecks when nothing is announced: every removal
/// from `building` is announced, so this only bounds a missed wake-up.
const RECHECK: Duration = Duration::from_secs(1);

/// Seeds the folder `path` names from its nearest indexed sibling worktree and answers how that went.
/// The root is the git worktree `path` is in (canonical), or the path itself outside git; a path that is not a
/// folder (a file, or nothing) is `NoSibling`. A root the project-path check refuses (a sensitive system directory
/// such as `/`, or a sensitive tree in the service's home such as `.ssh`) is `Failed` with the refusal, before any
/// wait or discard (`4fdda779 seed.ts:1050`). A root whose seed, cold build or abandoned-index discard is already
/// under way here (`building`) is waited for by `await_under_way`, the lock released meanwhile. When the wait ends, a
/// root with an index is `AlreadyIndexed`, or `Failed` with "the abandoned index of <root> could not be discarded"
/// while that index is still judged abandoned (a discard was refused meanwhile; `existing_index`). A root with no
/// index is `Failed` with the message of the seed or cold build queued for it, or that it ended with no index; a
/// stop of the service, or nothing queued after a discard, is `Failed` too.
/// Otherwise a root a rebuild holds is `Failed` with `REBUILD_IN_PROGRESS_MESSAGE`, whether or not it has an index
/// (the rebuild is checked before the index); a root with an index is `AlreadyIndexed`, unless a killed build left
/// it (`is_abandoned_index`, which needs a repository entry at the root that ccvcslib's `own_repository` sees, so only
/// a git worktree's). One outside git, refused the copy-in path, or with no sibling `nearest_source` picks is
/// `NoSibling`, an abandoned index kept as it is.
/// With a sibling, an abandoned index is discarded first (`discard_abandoned_root`), and the seed is queued under the
/// lock the discard answers, so a caller waiting on the discard waits for that seed once it is queued. A refused
/// discard is judged again (`refused_discard`): while the root's seed, cold build or another discard is under way
/// here it is waited for as above; else it is answered by `existing_index`, as above. The `Seed` job is queued
/// (`queue_seed`, its error logged and `Failed`) and waited for with no deadline: done is `Seeded`; failed is
/// `AlreadyIndexed` when the root has an index anyway (another process indexed it, the seed's `TargetTaken`), else
/// `Failed` with the job's message.
///
/// The request is explicit, so `CODEGRAPH_NO_AUTO_SEED` is not read and a cold build is never queued. A seeded root
/// is then held (`hold_root`), as an `ensure`'s seed is, so its catch-up follows (spec rule 9); the answer is `Seeded`
/// whatever the hold makes of it. It runs no cold-build admission: it never cold-builds, and the
/// fork's seed half has none (`4fdda779 seed.ts:1044-1092`). No lock is held across the git calls. The fork at pin
/// 4fdda779 has no `seedWorktree` request; the abandoned index follows `seedOrBuild`'s seed half, which discards
/// only right before a replacement (`4fdda779 seed.ts:1039-1042, 1065-1067`).
pub(super) fn seed_worktree(shared: &ServiceShared, path: &Path) -> SeedOutcome {
    let path = canonical_path(path);
    if !path.is_dir() {
        return SeedOutcome::NoSibling;
    }
    let worktree = git_worktree_root(&GitVcs::default(), &path);
    let root = worktree.clone().unwrap_or(path);
    if let Some(message) = validate_project_path_with_home(&root, shared.options.home.as_deref()) {
        return SeedOutcome::Failed { message };
    }
    let key = root_key(&root);
    let state = shared.lock();
    if state.building.contains(&key) {
        return await_under_way(shared, state, &root, key);
    }
    if is_rebuild_in_progress(&root) {
        return SeedOutcome::Failed { message: REBUILD_IN_PROGRESS_MESSAGE.into() };
    }
    drop(state);
    let initialized = is_initialized(&root);
    let abandoned = initialized && is_abandoned_index(&root, &is_rebuild_in_progress);
    if initialized && !abandoned {
        return SeedOutcome::AlreadyIndexed { root: key };
    }
    seed_with_sibling(shared, &root, key, worktree.is_some(), abandoned)
}

/// The seed of `root`, which has no index or an abandoned one: `NoSibling` outside git (`in_git` false), when the
/// copy-in path is refused, or with no sibling `nearest_source` picks; else the abandoned index is discarded first
/// (a refused discard answers by `refused_discard`) and the seed is queued and waited for by `seed_from`.
fn seed_with_sibling(shared: &ServiceShared, root: &Path, key: String, in_git: bool, abandoned: bool) -> SeedOutcome {
    if !in_git || !copy_in_applies(&shared.options.state_dir, root) {
        return SeedOutcome::NoSibling;
    }
    let Some((_, source)) = nearest_source(root) else {
        return SeedOutcome::NoSibling;
    };
    if !abandoned {
        return seed_from(shared, shared.lock(), root, key, &source);
    }
    match discard_abandoned_root(shared, root) {
        Some(state) => seed_from(shared, state, root, key, &source),
        None => refused_discard(shared, root, key),
    }
}

/// The answer after `discard_abandoned_root` refused `root`: a seed, cold build or discard of it under way here
/// (`building`) is waited for as `await_under_way` does; else `existing_index`.
fn refused_discard(shared: &ServiceShared, root: &Path, key: String) -> SeedOutcome {
    let state = shared.lock();
    if state.building.contains(&key) {
        return await_under_way(shared, state, root, key);
    }
    drop(state);
    existing_index(root, key)
}

/// The answer for `root` with an index, called with the lock released: `Failed` while the index is judged abandoned
/// (a killed build left it and its discard was refused), else `AlreadyIndexed`.
fn existing_index(root: &Path, key: String) -> SeedOutcome {
    if is_abandoned_index(root, &is_rebuild_in_progress) {
        return SeedOutcome::Failed { message: format!("the abandoned index of {key} could not be discarded") };
    }
    SeedOutcome::AlreadyIndexed { root: key }
}

/// Under `state`, queues the seed of `root` from `source` and waits for it (a seed that ended ok is then held with
/// `hold_root`), unless a seed or cold build of `root` was queued while the lock was released: then that one is
/// waited for instead.
fn seed_from<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    root: &Path,
    key: String,
    source: &Path,
) -> SeedOutcome {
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
        Ok(_) => {
            hold_root(shared, root);
            SeedOutcome::Seeded { root: key }
        }
        Err(_) if is_initialized(root) => SeedOutcome::AlreadyIndexed { root: key },
        Err(e) => SeedOutcome::Failed { message: e.message().to_string() },
    }
}

/// Waits, the lock released meanwhile, for the work under way on `key` and answers by the job queued for it. A `Seed`
/// or `ColdBuild` job of `key` running or waiting is waited for to its end (`await_job_until`, registered while the
/// lock still shows the job, so its outcome is kept): `existing_index` when `root` then has an index, else `Failed`
/// with the job's message (or that it ended with no index). While `key` is in `building` with no such job (a
/// discard under way, whose caller queues the job under the lock the discard answers) it waits for the next
/// announcement and looks again; a stop meanwhile is `Failed`. Once `key` is not building and nothing is queued:
/// `existing_index` when `root` has an index, else `Failed` saying nothing was queued.
fn await_under_way(
    shared: &ServiceShared,
    mut state: MutexGuard<'_, ServiceState>,
    root: &Path,
    key: String,
) -> SeedOutcome {
    loop {
        if let Some(id) = queued_job(&state, &key) {
            let (state, outcome) = await_job_until(shared, state, &id, None, &|_| None);
            drop(state);
            return match outcome {
                _ if is_initialized(root) => existing_index(root, key),
                Err(e) => SeedOutcome::Failed { message: e.message().to_string() },
                Ok(_) => SeedOutcome::Failed { message: format!("the seed or build of {key} ended with no index") },
            };
        }
        if !state.building.contains(&key) {
            break;
        }
        if state.stopping {
            return SeedOutcome::Failed { message: "the index builder is stopping".into() };
        }
        state = shared.wait(state, RECHECK);
    }
    drop(state);
    if is_initialized(root) {
        return existing_index(root, key);
    }
    SeedOutcome::Failed { message: format!("no seed or build of {key} was queued after the work under way") }
}

/// The id of the `Seed` or `ColdBuild` job of `key` running or waiting in the queue, if there is one.
fn queued_job(state: &ServiceState, key: &str) -> Option<String> {
    let queue = state.queue.state();
    queue
        .running
        .into_iter()
        .chain(queue.waiting)
        .find(|job| job.root == key && matches!(job.kind, JobKind::Seed | JobKind::ColdBuild))
        .map(|job| job.id)
}
