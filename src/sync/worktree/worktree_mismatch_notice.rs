//! `worktree_mismatch_notice`: the one-line prefix for a tool answer from a borrowed index.

use super::WorktreeIndexMismatch;

/// The fork's `worktreeMismatchNotice`, word for word. One line, because read tools answer inline and the notice
/// rides on the payload the agent is already reading.
pub fn worktree_mismatch_notice(m: &WorktreeIndexMismatch) -> String {
    format!(
        "⚠ CodeGraph results below come from a different git worktree ({}), not where you're working ({}) — they may \
         reflect another branch, and symbols changed only here are missing. Run \"codegraph init -i\" here for a \
         worktree-local index.",
        m.index_root.display(),
        m.worktree_root.display()
    )
}
