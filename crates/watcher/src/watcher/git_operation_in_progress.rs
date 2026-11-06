//! `git_operation_in_progress`: whether git is rewriting the work tree right now.

use std::path::{Path, PathBuf};

/// The locks git holds while a command rewrites the index or moves HEAD (checkout, merge, rebase steps, reset,
/// commit). Files appear and vanish in waves while either exists, so a burst emitted mid-operation would be a
/// half-applied tree.
const GIT_LOCKS: [&str; 2] = ["index.lock", "HEAD.lock"];

/// Whether `root`'s per-worktree git folder holds one of `GIT_LOCKS`. `root` is the work tree's top level (an index
/// always covers its whole worktree, SPEC item 3), so its `.git` is a folder (a main checkout) or a file naming the
/// folder (`gitdir: <path>`, a linked worktree or submodule). Read from disk, not asked of git: it runs on every
/// emission. Outside git it is always false.
pub(super) fn git_operation_in_progress(root: &Path) -> bool {
    per_worktree_git_dir(root).is_some_and(|dir| GIT_LOCKS.iter().any(|lock| dir.join(lock).exists()))
}

fn per_worktree_git_dir(root: &Path) -> Option<PathBuf> {
    let dot_git = root.join(".git");
    if dot_git.is_dir() {
        return Some(dot_git);
    }
    let text = std::fs::read_to_string(&dot_git).ok()?;
    let target = text.lines().find_map(|line| line.strip_prefix("gitdir:"))?.trim();
    let target = Path::new(target);
    Some(if target.is_absolute() { target.to_path_buf() } else { root.join(target) })
}
