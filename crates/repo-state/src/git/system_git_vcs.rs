//! `SystemGit`'s `Vcs` impl: every question asked of `GitVcs::default()`.

use std::path::{Path, PathBuf};

use super::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, SystemGit, Vcs, VcsError, WorkingCopyFiles};

/// Lets a caller holding a `SystemGit` pass it where a `&dyn Vcs` is taken; the answers are `GitVcs`'s under the
/// Lifecycle policy, with `git_run`'s bound, not `SystemGit`'s own 5 s one.
impl Vcs for SystemGit {
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        GitVcs::default().revision(dir)
    }

    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        GitVcs::default().changed_between(dir, from, to)
    }

    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        GitVcs::default().dirty_paths(dir)
    }

    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        GitVcs::default().files(dir)
    }

    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        GitVcs::default().is_ignored(dir, path)
    }

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        GitVcs::default().ignored_folders(dir)
    }

    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        GitVcs::default().ignore_rule_files(dir)
    }

    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        GitVcs::default().nested_repositories(dir)
    }

    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        GitVcs::default().untracked_folders(dir)
    }

    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        GitVcs::default().shared_store(dir)
    }

    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        GitVcs::default().sibling_working_copies(dir)
    }

    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        GitVcs::default().working_copy_root(dir)
    }

    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        GitVcs::default().revision_distance(dir, a, b)
    }
}
