//! `Vcs`: the questions Tessera asks the version-control system.

use super::{ChangedPath, Revision, SiblingWorkingCopy, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

/// The questions of R-24.5 / S-98: eight questions plus question 9; a question may have more than one method.
/// Every method runs in `dir` as given (no walk up to the nearest existing folder) and returns paths as the
/// version-control system prints them (not canonicalized): callers keep their own walk-up and canonical step. Each
/// method's doc names the call sites whose question it answers (paths from the repository root).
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

    /// 5. The entries the working copy ignores under `dir`, collapsed (a wholly ignored folder is one entry ending
    /// in `/`; an ignored file outside one is listed by itself), relative to `dir`, the whole-`dir` entry left out.
    /// Reproduces crates/source-files/src/discover/git/list_ignored_dirs.rs:12 and
    /// crates/source-files/src/discover/git/list_git_ignored_directories.rs:15-16 (which names its root a second
    /// time, the folder the call already runs in); callers keep their own filtering (list_ignored_dirs keeps entries
    /// ending in `/`; list_git_ignored_directories normalizes them and appends `/`).
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 5. The ignore-rule files the fork reads for `dir`'s working copy, in reading order: first the exclude file in
    /// the store `dir`'s own store entry names (for a linked worktree that is its per-worktree folder, which git
    /// itself does not read; git reads the common store's; S-103), returned whether or not it exists, then the file
    /// the user configured outside it, a leading `~` expanded with `HOME`; empty when neither applies. A failure to read the configuration is an Err only when there is no exclude file to return.
    /// Reproduces crates/source-files/src/discover/ignore/read_git_exclude_extra_patterns.rs:15-29 and its
    /// `expand_user_path` (:34-42); the caller keeps the exists check and the reading.
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError>;

    /// 6. The nested repositories `dir`'s working copy tracks by revision, in listing order.
    /// Reproduces crates/source-files/src/discover/git/discover_embedded_repo_roots.rs:45-55.
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 6. The untracked, not-ignored entries under `dir`, collapsed as `ignored_folders` collapses them, relative
    /// to `dir`, the whole-`dir` entry left out. Reproduces
    /// crates/source-files/src/discover/git/discover_embedded_repo_roots.rs:38-39 (the caller keeps its
    /// `/`-ending and defaults filter).
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 7. The store `dir`'s working copy shares with its siblings; NotAWorkingCopy outside one; Failed when the
    /// answer is not valid UTF-8, since such a path cannot be given back faithfully.
    /// Reproduces crates/repo-state/src/worktree/common_dir_answer_of.rs:13-24; asked by
    /// crates/shared/src/git/git_common_dir.rs:11-14.
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError>;

    /// 7. Every working copy sharing `dir`'s store, with the revision each has checked out.
    /// Reproduces crates/repo-state/src/worktree/list_git_worktrees.rs:14-19.
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError>;

    /// 8. The root of the working copy `dir` is in; Failed when the answer is not valid UTF-8, since such a path
    /// cannot be given back faithfully. Reproduces crates/repo-state/src/worktree/git_worktree_root.rs:11-13,
    /// crates/source-files/src/discover/git/git_visible_files.rs:20 and
    /// crates/index/src/hooks/block_owner_owns.rs:15; asked by crates/shared/src/git/git_worktree_root.rs:10-14.
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError>;

    /// 9. How many revisions are on either side of `a` and `b` (their symmetric difference); both must be revision
    /// ids (Failed otherwise, before anything runs). Reproduces
    /// crates/repo-state/src/worktree/git_commit_distance_distance.rs:11-22; the walk-up at :14 stays with the
    /// caller.
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError>;
}
