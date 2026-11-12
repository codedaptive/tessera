//! `check_kit_releases`: the Moot Kit release report, asking git for each repository's tags.

use super::check_kit_releases_with;
use ::repo_state::GitVcs;

/// `check_kit_releases_with` over `git.release_tags` (`git ls-remote --tags origin` from each checkout). Each call is
/// bounded by vcs's `git_run`: 10 s without progress and 60 s in all, not `SystemGit`'s 5 s.
pub fn check_kit_releases(git: &GitVcs, repos: &str) -> Result<String, String> {
    check_kit_releases_with(&|dir| git.release_tags(dir), repos)
}
