//! `classify_nested_repository`: `classify_nested_repository_vcs` for a caller holding a `&dyn Git`.

use std::path::Path;

use super::{classify_nested_repository_vcs, NestedVerdict};
use crate::{Git, GitAsVcs};

/// `classify_nested_repository_vcs` asked through `GitAsVcs(git)`: same verdicts, git's two `rev-parse` questions.
/// Kept beside the Vcs entry points for callers outside sync until r24-vcs-sync-remove deletes it (S-102).
pub fn classify_nested_repository(git: &dyn Git, start_path: &Path, index_root: &Path) -> NestedVerdict {
    classify_nested_repository_vcs(&GitAsVcs(git), start_path, index_root)
}
