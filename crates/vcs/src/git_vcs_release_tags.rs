//! `GitVcs::release_tags`: the tags a working copy's `origin` remote has (off the `Vcs` trait: release tooling for
//! this build's own repositories, not a question about the user's working copy).

use super::git_run::git_run;
use super::release_tags_reply::release_tags_reply;
use super::{GitVcs, VcsError};
use std::path::Path;

impl GitVcs {
    /// `git ls-remote --tags origin` in `dir`, read by `release_tags_reply`: stdout trimmed, or an exit as
    /// Failed("<status or signal>: <first stderr line>"). Same command and output handling as
    /// crates/builder/src/kit_release/check_kit_releases.rs:30 reads through SystemGit
    /// (crates/repo-state/src/git/system_git_run_within.rs:56), so the "git exited ..." line of
    /// check_kit_releases.rs:40-45 reads the same. The bound is `git_run`'s (10 s stuck, 60 s in all), not
    /// SystemGit's 5 s.
    pub fn release_tags(&self, dir: &Path) -> Result<String, VcsError> {
        release_tags_reply(git_run(dir, &["ls-remote", "--tags", "origin"], self.policy))
    }
}
