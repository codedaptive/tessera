//! `judged_worktree`: the working tree whose listing decides a registered root (fork 4fdda779 teardown.ts
//! `judgedWorktree`).

use std::path::{Path, PathBuf};

use super::is_absent::is_absent;
use super::{RegisteredProject, PROJECT_FLAG_SEEDED};

/// The fork's `judgedWorktree`: the root itself when the record is SEEDED (a seed, the only registration that sets
/// SEEDED, makes its index at a git worktree's toplevel); otherwise the nearest folder at or above the root whose
/// `.git` is not absent by lstat (`is_absent`: a dangling link counts as present), and the root when none has one.
pub(crate) fn judged_worktree(rec: &RegisteredProject) -> PathBuf {
    let root = Path::new(&rec.root);
    if rec.flags & PROJECT_FLAG_SEEDED != 0 {
        return root.to_path_buf();
    }
    root.ancestors().find(|dir| !is_absent(&dir.join(".git"))).unwrap_or(root).to_path_buf()
}
