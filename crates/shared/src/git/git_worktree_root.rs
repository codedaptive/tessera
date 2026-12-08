//! The root of the git working tree a directory is in.
//! It goes once server and sync move to `working_copy_root`, which asks the caller's `Vcs`.

use super::{canonical_path, nearest_existing_directory, GitEnvPolicy};
use ccvcslib::{GitVcs, Vcs};
use std::path::{Path, PathBuf};

/// The toplevel of `dir`'s working tree, canonical, so a linked spelling of `dir` gives the real root. It asks
/// ccvcslib's `GitVcs::working_copy_root` in `dir`'s nearest existing directory under `policy`; `GitVcs` owns the
/// bounded wait and the environment. A linked worktree is its own root. None outside git, or when git fails.
pub fn git_worktree_root(dir: &Path, policy: GitEnvPolicy) -> Option<PathBuf> {
    let cwd = nearest_existing_directory(dir)?;
    let root = GitVcs { policy }.working_copy_root(&cwd).ok()?;
    Some(canonical_path(&root))
}
