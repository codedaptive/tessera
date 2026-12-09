//! `nearest_source`: the sibling worktree a worktree with no index is seeded from (the fork's sibling choice in
//! `seedOrBuild`, worktree-lifecycle/seed.ts:1044-1107).

use std::path::{Path, PathBuf};

use crate::folder::is_rebuild_in_progress_in;
use crate::seed::sibling_indexes;
use ::repo_state::{git_worktree_root, list_git_worktrees, pick_nearest_indexed_sibling, GitCommitDistance};
use ::shared::git::default_vcs;

/// The worktree `path` is in and the sibling worktree nearest it by commits with an index in `folder` (None: the
/// default folder) that may be seeded from. A sibling another live process is rebuilding in that folder
/// (`is_rebuild_in_progress_in`) is not a source, nor is one whose index is an overlay (`is_seed_source`); one
/// indexed only under another folder name has no index here. It takes no service lock, so the caller must not hold
/// one across its slow git calls.
pub(super) fn nearest_source(path: &Path, folder: Option<&str>) -> Option<(PathBuf, PathBuf)> {
    let vcs = default_vcs();
    let worktree = git_worktree_root(&vcs, path)?;
    let entries = list_git_worktrees(&vcs, &worktree)?;
    let siblings = sibling_indexes(&entries, &|p| is_rebuild_in_progress_in(p, folder), folder);
    let distance = GitCommitDistance { vcs: &vcs, dir: worktree.clone() };
    let source = pick_nearest_indexed_sibling(&worktree, &siblings, &distance)?;
    Some((worktree, source))
}
