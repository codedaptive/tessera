//! `worktree_mismatch_warning`: the multi-line text for a borrowed index.

use super::WorktreeIndexMismatch;

/// The fork's `worktreeMismatchWarning`, word for word (Tessera's output text matches the fork's).
pub fn worktree_mismatch_warning(m: &WorktreeIndexMismatch) -> String {
    format!(
        "This CodeGraph index belongs to a different git working tree.\n  Running in: {}\n  Index from: {}\n\
         Results reflect that tree's code (often a different branch), not this worktree — symbols changed only here \
         are missing. Run \"codegraph init -i\" in this worktree for a worktree-local index.",
        m.worktree_root.display(),
        m.index_root.display()
    )
}
