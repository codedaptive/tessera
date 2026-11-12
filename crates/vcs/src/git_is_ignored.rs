//! `git_is_ignored`: whether git ignores one path.

use super::git_reply::GitReply;
use super::git_run::git_run;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git check-ignore -q <path made absolute>` run in `dir`, as
/// crates/source-files/src/discover/git/is_ignored_by_enclosing_repo.rs:9-11 asks it: exit 0 is ignored, exit 1
/// is not ignored, anything else its `reply_error`. A path that cannot be made absolute is passed as given.
pub(crate) fn git_is_ignored(policy: GitEnvPolicy, dir: &Path, path: &Path) -> Result<bool, VcsError> {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    match git_run(dir, &["check-ignore", "-q", &absolute.to_string_lossy()], policy) {
        GitReply::Ok(_) => Ok(true),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        other => Err(reply_error(other)),
    }
}
