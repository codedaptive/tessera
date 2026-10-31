use std::path::PathBuf;

use super::{worktree_mismatch_warning, WorktreeIndexMismatch};

#[test]
fn names_both_trees_and_the_fix() {
    let m = WorktreeIndexMismatch { worktree_root: PathBuf::from("/r/wt"), index_root: PathBuf::from("/r") };
    let text = worktree_mismatch_warning(&m);
    assert!(text.starts_with("This CodeGraph index belongs to a different git working tree.\n"));
    assert!(text.contains("  Running in: /r/wt\n  Index from: /r\n"));
    assert!(text.ends_with("Run \"codegraph init -i\" in this worktree for a worktree-local index."));
}
