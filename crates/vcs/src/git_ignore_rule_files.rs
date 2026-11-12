//! `git_ignore_rule_files`: the ignore-rule files configured for a working copy outside it.

use super::git_run::git_run;
use super::rule_files_reply::rule_files_reply;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git config --get core.excludesFile` in `dir`, read by `rule_files_reply` with `HOME` for a leading `~`. Same
/// command and output handling as crates/source-files/src/discover/ignore/read_git_exclude_extra_patterns.rs:21-29
/// and its `expand_user_path` (:34-42); that site's `-C <root>` names the folder git already runs in, so it is
/// left out here.
pub(crate) fn git_ignore_rule_files(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let reply = git_run(dir, &["config", "--get", "core.excludesFile"], policy);
    rule_files_reply(reply, std::env::var_os("HOME").map(PathBuf::from).as_deref())
}
