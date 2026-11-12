//! `GitAsVcs::ask`: one `git rev-parse` question answered as a path.

use std::path::{Path, PathBuf};

use super::{GitAnswer, GitAsVcs, VcsError};

impl GitAsVcs<'_> {
    /// Runs `git <args>` in `dir`. A non-empty answer is the path as printed; an empty one is Failed. Exit 128 with
    /// "not a git repository" (any case; `SystemGit` sets `LC_ALL=C`) is NotAWorkingCopy, any other exit Failed
    /// with git's trimmed stderr, and a git that could not be asked Unavailable.
    pub(super) fn ask(&self, dir: &Path, args: &[&str]) -> Result<PathBuf, VcsError> {
        match self.0.run(dir, args) {
            GitAnswer::Ok(out) if out.is_empty() => {
                Err(VcsError::Failed(format!("git {} printed nothing", args.join(" "))))
            }
            GitAnswer::Ok(out) => Ok(PathBuf::from(out)),
            GitAnswer::Exit { status: Some(128), stderr } if stderr.to_lowercase().contains("not a git repository") => {
                Err(VcsError::NotAWorkingCopy)
            }
            GitAnswer::Exit { stderr, .. } => Err(VcsError::Failed(stderr.trim().to_string())),
            GitAnswer::Unavailable => Err(VcsError::Unavailable),
        }
    }
}
