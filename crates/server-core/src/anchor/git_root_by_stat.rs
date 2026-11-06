//! The nearest git entry above the real location of a call's path, without spawning git.

use crate::shared::git::canonical_with_missing_tail;
use std::path::{Path, PathBuf};

/// A main checkout's `.git` directory and a linked worktree's `.git` file both mark a worktree root.
/// Resolve the existing prefix first so a symlink with a missing tail follows its target's ancestors.
pub(crate) fn git_root_by_stat(project_path: &Path) -> Option<PathBuf> {
    canonical_with_missing_tail(project_path)
        .ancestors()
        .find(|dir| dir.join(".git").exists())
        .map(Path::to_path_buf)
}
