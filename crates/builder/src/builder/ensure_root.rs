//! `ensure_root`: the `ensure` request (the fork's `BuilderService.ensure`, without seeding).

use std::path::{Path, PathBuf};

use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::rearm_watch::rearm_watch;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::{EnsureOutcome, UnbuiltDirectory};
use ::shared::git::canonical_path;
use ::store::location::database_path;
use crate::JobKind;

/// Makes the index that answers `project_path` ready. Its root is the nearest folder at or above the path that has
/// an index; with none, the path itself, whose cold build is queued (`building`). A root whose cold build is queued
/// or running answers `building`, as does one a rebuild holds (`RebuildFences::rebuild_held`: another process's
/// `rebuild.pid`, or this service's fence), with no cold build queued; one whose build failed in this builder
/// answers `none`, as does a path that is not a folder. An indexed root is held (`hold_root`), and every outcome of
/// the hold but a rebuild (`building`, nothing opened) answers `ready`: the open ran, or is queued behind a running
/// job, or another process writes the root (the server opens read-only what is on disk). A watcher parked by lock
/// contention is re-armed first.
///
/// The worktree-seed feature brings the rest of the fork's root choice: seeding from a sibling worktree, the
/// session anchor, refusing an unsafe root, a git repository nested in an indexed one, an abandoned index.
pub(super) fn ensure_root(shared: &ServiceShared, project_path: &str) -> EnsureOutcome {
    let path = canonical_path(Path::new(project_path));
    if !path.is_dir() {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    let indexed: Option<PathBuf> = path.ancestors().find(|dir| database_path(dir).is_file()).map(Path::to_path_buf);
    let root = indexed.clone().unwrap_or(path);
    let key = root_key(&root);
    let mut state = shared.lock();
    if state.building.contains(&key) {
        return EnsureOutcome::Building { root: key };
    }
    if state.failed_builds.contains(&key) {
        return EnsureOutcome::NoIndex {
            worktree: None,
            unbuilt: Some(UnbuiltDirectory { root: key, unsafe_reason: None }),
        };
    }
    if indexed.is_none() {
        if state.fences.rebuild_held(&root) {
            return EnsureOutcome::Building { root: key };
        }
        return match state.queue.enqueue(JobKind::ColdBuild, &key, &[]) {
            Ok(_) => {
                state.building.insert(key.clone());
                shared.notify();
                EnsureOutcome::Building { root: key }
            }
            Err(e) => {
                drop(state);
                shared.log(&format!("could not queue the cold build of {key}: {e}"));
                EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
            }
        };
    }
    drop(state);
    rearm_watch(shared, &root);
    match hold_root(shared, &root) {
        HoldResult::Rebuilding => EnsureOutcome::Building { root: key },
        HoldResult::Held | HoldResult::Opening | HoldResult::Failed(_) => EnsureOutcome::Ready { root: key },
    }
}
