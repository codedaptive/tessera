//! `folder_revision_moved`: `revision_moved` asked of the folder's working copy.
//! No sibling test: it runs the real `Vcs`. The integration test `crates/tessera/tests/tools/tool_explore_revision_moved.rs`
//! proves it through explore; `revision_moved_tests.rs` proves the rule it applies.

use super::revision_move::RevisionMove;
use super::revision_moved::revision_moved;
use ::shared::git::default_vcs;
use ::store::LayerState;
use std::path::Path;

/// `revision_moved` over the program's `Vcs` (`default_vcs`), so a caller with no dependency on it can ask.
pub fn folder_revision_moved(root: &Path, states: &[LayerState]) -> Option<RevisionMove> {
    revision_moved(&default_vcs(), root, states)
}
