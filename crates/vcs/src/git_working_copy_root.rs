//! `git_working_copy_root`: the top folder of the working copy a folder is in.

use super::git_run::git_run;
use super::reply_utf8_line::reply_utf8_line;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --show-toplevel` in `dir`, trimmed, as git prints it; an empty answer, or one that is not UTF-8,
/// is Failed. The command of crates/repo-state/src/worktree/git_worktree_root.rs:11-13,
/// crates/source-files/src/discover/git/git_visible_files.rs:20 and crates/index/src/hooks/block_owner_owns.rs:15;
/// asked by crates/shared/src/git/git_worktree_root.rs:10-14.
pub(crate) fn git_working_copy_root(policy: GitEnvPolicy, dir: &Path) -> Result<PathBuf, VcsError> {
    reply_utf8_line(git_run(dir, &["rev-parse", "--show-toplevel"], policy)).map(PathBuf::from)
}
