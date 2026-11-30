//! `nearest_source`: the sibling worktree a worktree with no index is seeded from (the fork's sibling choice in
//! `seedOrBuild`, worktree-lifecycle/seed.ts:1044-1107).

use std::path::{Path, PathBuf};

use crate::seed::sibling_indexes;
use ::host_lock::writer::is_rebuild_in_progress;
use ::repo_state::{git_worktree_root, list_git_worktrees, pick_nearest_indexed_sibling, GitCommitDistance, GitVcs};

/// The worktree `path` is in and the sibling worktree nearest it by commits with an index that may be seeded from.
/// A sibling another live process is rebuilding (`is_rebuild_in_progress`) is not a source. It takes no service
/// lock, so the caller must not hold one across its slow git calls.
pub(super) fn nearest_source(path: &Path) -> Option<(PathBuf, PathBuf)> {
    let vcs = GitVcs::default();
    let worktree = git_worktree_root(&vcs, path)?;
    let entries = list_git_worktrees(&vcs, &worktree)?;
    let siblings = sibling_indexes(&entries, &is_rebuild_in_progress);
    let distance = GitCommitDistance { vcs: &vcs, dir: worktree.clone() };
    let source = pick_nearest_indexed_sibling(&worktree, &siblings, &distance)?;
    Some((worktree, source))
}
