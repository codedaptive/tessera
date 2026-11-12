//! `git_ignored_folders`: the entries git ignores under a folder, collapsed.

use super::git_run::git_run;
use super::listed_entries::listed_entries;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git ls-files -z -o -i --exclude-standard --directory` in `dir`, read by `listed_entries`: a wholly ignored
/// folder is one entry ending in `/`, relative to `dir`. Same command and output handling as
/// crates/source-files/src/discover/git/list_ignored_dirs.rs:12 and
/// crates/source-files/src/discover/git/list_git_ignored_directories.rs:15-16.
pub(crate) fn git_ignored_folders(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let args = ["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"];
    reply_text(git_run(dir, &args, policy)).map(|text| listed_entries(&text))
}
