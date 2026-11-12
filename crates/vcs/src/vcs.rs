//! `Vcs`: the questions Tessera asks the version-control system.

use super::{ChangedPath, Revision, SiblingWorkingCopy, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

/// One method per question of R-24.5 / S-89. Every method runs in `dir` as given (no walk up to the nearest
/// existing folder) and returns paths as the version-control system prints them (not canonicalized): callers keep
/// their own walk-up and canonical step. Each method's doc names the call sites whose question it answers (paths
/// from the repository root).
pub trait Vcs {
    /// 1. The revision checked out in `dir`'s working copy; an empty answer is Failed.
    /// Reproduces crates/index/src/git_state/begin_git_index_state.rs:25.
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError>;

    /// 2. The paths (relative to the working copy's root) that differ between `from` and `to`, which must be
    /// object ids (Failed otherwise, before anything runs). No call site asks this today; R-24.5 names the question.
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError>;

    /// 3. The paths below `dir`, relative to it, that differ from the checked-out revision (modified, staged,
    /// deleted, renamed from and to, unmerged, untracked), in the system's order without repeats.
    /// Reproduces crates/index/src/git_state/git_changed_paths.rs:18-57.
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 4. The tracked files, nested repositories and untracked, not-ignored entries listed for `dir`.
    /// Reproduces crates/source-files/src/discover/git/collect_git_files.rs:32 and :44, with
    /// crates/source-files/src/discover/git/ls_files_staged.rs:10-12.
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError>;

    /// 5. Whether the working copy `dir` is in ignores `path`; a relative `path` is taken relative to `dir`.
    /// Reproduces crates/source-files/src/discover/git/is_ignored_by_enclosing_repo.rs:9-11.
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError>;

    /// 6. The nested repositories `dir`'s working copy tracks by revision, in listing order.
    /// Reproduces crates/source-files/src/discover/git/discover_embedded_repo_roots.rs:45-55.
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 7a. The root of the working copy `dir` is in.
    /// Reproduces crates/repo-state/src/worktree/git_worktree_root.rs:11-13,
    /// crates/shared/src/git/git_worktree_root.rs:9-16, crates/source-files/src/discover/git/git_visible_files.rs:20
    /// and crates/index/src/hooks/block_owner_owns.rs:15.
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError>;

    /// 7b. The store `dir`'s working copy shares with its siblings; NotAWorkingCopy outside one.
    /// Reproduces crates/repo-state/src/worktree/common_dir_answer_of.rs:13-24 and
    /// crates/shared/src/git/git_common_dir.rs:9-20.
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError>;

    /// 7c. Every working copy sharing `dir`'s store, with the revision each has checked out.
    /// Reproduces crates/repo-state/src/worktree/list_git_worktrees.rs:14-19.
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError>;
}
