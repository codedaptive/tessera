//! `find_unindexed_ignored_repos`: the gitignored child repos a default scan skips.

use std::path::Path;

use crate::extract::discover::defaults_only_ignore;
use crate::extract::discover::find_nested_git_repos;
use crate::extract::discover::list_ignored_dirs;
use crate::extract::discover::normalize_path;
use crate::extract::discover::optional_rules;
use crate::extract::discover::run_git;
use crate::extract::discover::ScanConfig;

/// How many skipped repos are named at most: enough to make the point; a caller says "+N more" past it.
const UNINDEXED_IGNORED_REPO_HINT_CAP: usize = 100;

/// The fork's `findUnindexedIgnoredRepos`, the inverse of the ignored side of `discover_embedded_repo_roots`: the
/// repos below a gitignored folder of `root` that `include_ignored` does not opt in, root-relative with a trailing
/// slash, so a caller can name them and offer the opt-in. Default-ignored folders are skipped; empty for a root git
/// does not know; at most 100.
pub fn find_unindexed_ignored_repos(root: &Path, config: &ScanConfig) -> Vec<String> {
    if run_git(root, &["rev-parse", "--git-dir"]).is_none() {
        return Vec::new();
    }
    let defaults = defaults_only_ignore();
    let include_ignored = optional_rules(&config.include_ignored);
    let opted_in = |rel: &str| include_ignored.as_ref().is_some_and(|rules| rules.ignores(&normalize_path(rel)));
    let mut repos = Vec::new();
    for dir in list_ignored_dirs(root) {
        if defaults.ignores(&dir) || opted_in(&dir) {
            continue;
        }
        for repo in find_nested_git_repos(&root.join(&dir), &dir) {
            if opted_in(&repo) {
                continue;
            }
            repos.push(repo);
            if repos.len() >= UNINDEXED_IGNORED_REPO_HINT_CAP {
                return repos;
            }
        }
    }
    repos
}
