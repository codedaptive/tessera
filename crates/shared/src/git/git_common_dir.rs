//! The git common dir of the repository a directory is in: what makes two worktrees one repository.

use super::{canonical_path, nearest_existing_directory};
use ccvcslib::{GitVcs, Vcs};
use std::path::{Path, PathBuf};

/// The canonical git common dir of `dir`'s repository: the `.git` every worktree of one repository shares (a
/// nested repository or submodule has its own). It asks ccvcslib's `GitVcs::shared_store` in `dir`'s nearest existing
/// directory under the Lifecycle policy; `GitVcs` owns the bounded wait and the environment, and resolves a
/// relative answer against that directory. None outside git, or when git fails.
pub fn git_common_dir(dir: &Path) -> Option<PathBuf> {
    let cwd = nearest_existing_directory(dir)?;
    let store = GitVcs::default().shared_store(&cwd).ok()?;
    Some(canonical_path(&store))
}
