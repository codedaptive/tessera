//! `git_worktree_root`: the working-tree root a folder belongs to.

use std::path::{Path, PathBuf};

use crate::shared::git::canonical_path;
use crate::sync::Git;

/// The fork's `gitWorktreeRoot`: `git rev-parse --show-toplevel` run in `dir`, canonical. The main checkout and each
/// linked worktree report their own distinct root, which is the distinction worktree detection relies on. `None`
/// when `dir` is not in a repository or git could not answer.
pub fn git_worktree_root(git: &dyn Git, dir: &Path) -> Option<PathBuf> {
    let answer = git.run(dir, &["rev-parse", "--show-toplevel"]);
    answer.stdout().map(|out| canonical_path(Path::new(out)))
}
