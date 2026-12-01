//! `LocatedRepository`: a worktree's repository, found from the files on disk without running git.

use std::path::PathBuf;

/// The fork's `Located` (teardown.ts:185-189, fork 4fdda779): the repository `locate_repository` found for a
/// worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedRepository {
    /// The repository's git common dir, an existing directory when located.
    pub common_dir: PathBuf,
    /// True when the worktree's own `.git` file led here; false when it is the recorded common dir.
    pub from_git_file: bool,
}
