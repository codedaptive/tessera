//! `judged_worktree`: the working tree whose listing decides a registered root (fork 4fdda779 teardown.ts
//! `judgedWorktree`). It needs real git worktrees and record files, so it has no sibling test: proved in
//! crates/tessera/tests/sync/builder_registry.rs by zit_judge_root_chooses_the_worktree.

use std::path::{Path, PathBuf};

use repo_state::{Vcs, WorktreeLink};

use super::{RegisteredProject, PROJECT_FLAG_SEEDED};

/// The fork's `judgedWorktree`: the root itself when the record is SEEDED (a seed, the only registration that sets
/// SEEDED, makes its index at a git worktree's toplevel); otherwise the nearest folder at or above the root whose
/// `.git` is not absent, as `vcs.worktree_link` answers it, and the root when none has one. Only `Absent` counts as
/// no `.git`: a dangling link answers `Unknown`, and a `vcs` error is taken as present too.
pub(crate) fn judged_worktree(vcs: &dyn Vcs, rec: &RegisteredProject) -> PathBuf {
    let root = Path::new(&rec.root);
    if rec.flags & PROJECT_FLAG_SEEDED != 0 {
        return root.to_path_buf();
    }
    root.ancestors()
        .find(|dir| !matches!(vcs.worktree_link(dir), Ok(WorktreeLink::Absent)))
        .unwrap_or(root)
        .to_path_buf()
}
