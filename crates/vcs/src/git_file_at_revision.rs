//! `git_file_at_revision`: a file's text at a commit.

use super::file_at_revision_reply::file_at_revision_reply;
use super::git_run::git_run;
use super::is_option_like::is_option_like;
use super::is_revision_id::is_revision_id;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git -c core.quotePath=false show <revision>:./<path>` in `dir`, read by `file_at_revision_reply`: `./` makes
/// `path` relative to `dir`. The revision must be an object id (`is_revision_id`), checked before git runs, as
/// `git_changed_between` does; a path `is_option_like` is then None without running git. The fork's pre-image read
/// (4fdda779 src/extensions/queries/orphans/index.ts:103), with `core.quotePath=false` as the fork's runner
/// (4fdda779 src/extensions/queries/shared/git.ts) sets it.
pub(crate) fn git_file_at_revision(
    policy: GitEnvPolicy,
    dir: &Path,
    revision: &Revision,
    path: &str,
) -> Result<Option<String>, VcsError> {
    if !is_revision_id(&revision.0) {
        return Err(VcsError::Failed("not a revision id".to_string()));
    }
    if is_option_like(path) {
        return Ok(None);
    }
    let object = format!("{}:./{path}", revision.0);
    file_at_revision_reply(git_run(dir, &["-c", "core.quotePath=false", "show", &object], policy))
}
