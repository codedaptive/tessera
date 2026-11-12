//! `GitAsVcs`'s `Vcs` impl: the working-copy root and the shared store through a `Git`; nothing else.

use std::path::{Path, PathBuf};

use super::{ChangedPath, GitAsVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

impl Vcs for GitAsVcs<'_> {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// `git rev-parse --git-common-dir` in `dir`. git prints it relative to `dir` unless it is absolute, so it is
    /// joined onto `dir` (an absolute answer kept), as `GitVcs` answers.
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.ask(dir, &["rev-parse", "--git-common-dir"]).map(|path| dir.join(path))
    }

    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// `git rev-parse --show-toplevel` in `dir`, as printed (git prints it absolute), as `GitVcs` answers.
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.ask(dir, &["rev-parse", "--show-toplevel"])
    }

    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}
