//! `nearest_source`: the sibling worktree a worktree with no index is seeded from (the fork's sibling choice in
//! `seedOrBuild`, worktree-lifecycle/seed.ts:1044-1107).

use std::path::{Path, PathBuf};

use super::service_shared::ServiceShared;
use crate::seed::sibling_indexes;
use ::repo_state::{git_worktree_root, list_git_worktrees, pick_nearest_indexed_sibling, GitCommitDistance, GitVcs};

/// The worktree `path` is in and the sibling worktree nearest it by commits with an index that may be seeded from.
/// The git calls are slow, so no service lock is held across them: each fence check takes it on its own.
pub(super) fn nearest_source(shared: &ServiceShared, path: &Path) -> Option<(PathBuf, PathBuf)> {
    let vcs = GitVcs::default();
    let worktree = git_worktree_root(&vcs, path)?;
    let entries = list_git_worktrees(&vcs, &worktree)?;
    let siblings = sibling_indexes(&entries, &|root| shared.lock().fences.rebuild_held(root));
    let distance = GitCommitDistance { vcs: &vcs, dir: worktree.clone() };
    let source = pick_nearest_indexed_sibling(&worktree, &siblings, &distance)?;
    Some((worktree, source))
}
