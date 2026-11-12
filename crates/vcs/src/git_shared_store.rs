//! `git_shared_store`: the git folder a working copy shares with its linked worktrees.

use super::git_run::git_run;
use super::reply_utf8_line::reply_utf8_line;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --git-common-dir` in `dir`, trimmed; git prints it relative to `dir` unless it is absolute, so
/// it is joined onto `dir` (not canonicalized). An empty answer, or one that is not UTF-8, is Failed; outside a
/// repository NotAWorkingCopy. The command of crates/repo-state/src/worktree/common_dir_answer_of.rs:13-24; asked
/// by crates/shared/src/git/git_common_dir.rs:11-14.
pub(crate) fn git_shared_store(policy: GitEnvPolicy, dir: &Path) -> Result<PathBuf, VcsError> {
    reply_utf8_line(git_run(dir, &["rev-parse", "--git-common-dir"], policy)).map(|line| dir.join(line))
}
