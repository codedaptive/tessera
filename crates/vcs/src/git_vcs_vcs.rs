//! `GitVcs`'s `Vcs` impl: each question delegated to its git function under the instance's policy.

use super::git_changed_between::git_changed_between;
use super::git_dirty_paths::git_dirty_paths;
use super::git_files::git_files;
use super::git_ignore_rule_files::git_ignore_rule_files;
use super::git_ignored_folders::git_ignored_folders;
use super::git_is_ignored::git_is_ignored;
use super::git_nested_repositories::git_nested_repositories;
use super::git_revision::git_revision;
use super::git_revision_distance::git_revision_distance;
use super::git_shared_store::git_shared_store;
use super::git_sibling_working_copies::git_sibling_working_copies;
use super::git_untracked_folders::git_untracked_folders;
use super::git_working_copy_root::git_working_copy_root;
use super::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

impl Vcs for GitVcs {
    /// `git_revision`; reproduces crates/index/src/git_state/begin_git_index_state.rs:25.
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        git_revision(self.policy, dir)
    }

    /// `git_changed_between`; no call site today (R-24.5 names the question).
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        git_changed_between(self.policy, dir, from, to)
    }

    /// `git_dirty_paths`; reproduces crates/index/src/git_state/git_changed_paths.rs:18-57.
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_dirty_paths(self.policy, dir)
    }

    /// `git_files`; reproduces crates/source-files/src/discover/git/collect_git_files.rs:32 and :44.
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        git_files(self.policy, dir)
    }

    /// `git_is_ignored`; reproduces crates/source-files/src/discover/git/is_ignored_by_enclosing_repo.rs:9-11.
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        git_is_ignored(self.policy, dir, path)
    }

    /// `git_ignored_folders`; reproduces crates/source-files/src/discover/git/list_ignored_dirs.rs:12 and
    /// crates/source-files/src/discover/git/list_git_ignored_directories.rs:15-16.
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_ignored_folders(self.policy, dir)
    }

    /// `git_ignore_rule_files`: `<git dir>/info/exclude` (when `dir` has its own `.git`), then `core.excludesFile`;
    /// reproduces crates/source-files/src/discover/ignore/read_git_exclude_extra_patterns.rs:15-29 and :34-42.
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_ignore_rule_files(self.policy, dir)
    }

    /// `git_nested_repositories`; reproduces
    /// crates/source-files/src/discover/git/discover_embedded_repo_roots.rs:45-55.
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_nested_repositories(self.policy, dir)
    }

    /// `git_untracked_folders`; reproduces crates/source-files/src/discover/git/discover_embedded_repo_roots.rs:38-39.
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_untracked_folders(self.policy, dir)
    }

    /// `git_shared_store` (an answer that is not UTF-8 is Failed); reproduces
    /// crates/repo-state/src/worktree/common_dir_answer_of.rs:13-24; asked by
    /// crates/shared/src/git/git_common_dir.rs:11-14.
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_shared_store(self.policy, dir)
    }

    /// `git_sibling_working_copies`; reproduces crates/repo-state/src/worktree/list_git_worktrees.rs:14-19.
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        git_sibling_working_copies(self.policy, dir)
    }

    /// `git_working_copy_root` (an answer that is not UTF-8 is Failed); reproduces
    /// crates/repo-state/src/worktree/git_worktree_root.rs:11-13 and the two other sites the trait lists; asked by
    /// crates/shared/src/git/git_worktree_root.rs:10-14.
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_working_copy_root(self.policy, dir)
    }

    /// `git_revision_distance`; reproduces crates/repo-state/src/worktree/git_commit_distance_distance.rs:11-22.
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        git_revision_distance(self.policy, dir, a, b)
    }
}
