//! `seed_or_build_with`: the seed half of the fork's `seedOrBuild` (`4fdda779 seed.ts:1044-1092`), with its
//! worktree-and-source lookup given.

use std::path::{Path, PathBuf};
use std::sync::MutexGuard;
use std::time::Instant;

use super::await_job_until::await_job_until;
use super::discard_abandoned_root::discard_abandoned_root;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::queue_seed::queue_seed;
use super::refused_discard_outcome::refused_discard_outcome;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::EnsureOutcome;
use crate::registry::copy_in_applies;
use ::store::location::is_initialized;

/// `seed_or_build` with the worktree-and-source lookup (`find`) given: seed_or_build passes the git lookup, tests
/// pass fakes. With a sibling to copy and `replace_abandoned`, the worktree's abandoned index is discarded right
/// before the seed is queued, under the lock the discard answers (`discard_abandoned_root`, `4fdda779
/// seed.ts:1065-1067`); a refused discard answers `refused_discard_outcome` and queues nothing.
pub(super) fn seed_or_build_with(
    shared: &ServiceShared,
    path: &Path,
    replace_abandoned: bool,
    find: &dyn Fn(&Path) -> Option<(PathBuf, PathBuf)>,
) -> Option<EnsureOutcome> {
    let (worktree, source) = find(path)?;
    // The R-24 seam's call site: a folder registered over a base never takes the copy-in path.
    if !copy_in_applies(&shared.options.state_dir, &worktree) {
        return None;
    }
    let key = root_key(&worktree);
    if !replace_abandoned {
        return Some(run_seed(shared, shared.lock(), &worktree, key, &source));
    }
    Some(match discard_abandoned_root(shared, &worktree) {
        Some(state) => run_seed(shared, state, &worktree, key, &source),
        None => refused_discard_outcome(shared, &worktree, key),
    })
}

/// Under `state`, queues `worktree`'s seed from `source` with `queue_seed`, unless its seed or cold build is already
/// under way (`building`), and waits for it until the open wait, counted from the queueing, has passed: the fork's
/// `runSeed` (builder/seed-host.ts:96-125). A queue error is logged and answers `none` naming the worktree.
fn run_seed<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    worktree: &Path,
    key: String,
    source: &Path,
) -> EnsureOutcome {
    if state.building.contains(&key) {
        return EnsureOutcome::Building { root: key };
    }
    let id = match queue_seed(shared, &mut state, &key, source) {
        Ok(id) => id,
        Err(e) => {
            drop(state);
            shared.log(&format!("could not queue the seed of {key} from {}: {e}", source.display()));
            return EnsureOutcome::NoIndex { worktree: Some(key), unbuilt: None };
        }
    };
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
