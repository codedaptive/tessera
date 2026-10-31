//! `find_ignored_embedded_repos`: embedded repos a repo's own ignore rules hide, when the project opted them in.

use std::path::Path;

use crate::extract::discover::defaults_only_ignore;
use crate::extract::discover::find_nested_git_repos;
use crate::extract::discover::GitignoreRules;
use crate::extract::discover::list_ignored_dirs;
use crate::extract::discover::normalize_path;

/// The fork's `findIgnoredEmbeddedRepos`: opt-in only. Without `include_ignored`, a gitignored folder (even one full
/// of clones) is left untouched, as every other tool leaves it. With it, the repos below each gitignored folder of
/// `repo_dir` that the opt-in covers, relative to `repo_dir` with a trailing slash. A whole folder opted in brings
/// every repo below it; otherwise each repo root is matched on its own, so `repos/a/` opts in that child even when
/// the ignore rule names its parent `repos/`. `prefix` is `repo_dir`'s scan-root-relative path. Default-ignored
/// folders are always skipped.
pub(in crate::extract::discover) fn find_ignored_embedded_repos(
    repo_dir: &Path,
    include_ignored: Option<&GitignoreRules>,
    prefix: &str,
) -> Vec<String> {
    let Some(include_ignored) = include_ignored else {
        return Vec::new();
    };
    let defaults = defaults_only_ignore();
    let opted_in = |rel: &str| include_ignored.ignores(&normalize_path(&format!("{prefix}{rel}")));
    let mut repos = Vec::new();
    for dir in list_ignored_dirs(repo_dir) {
        if defaults.ignores(&dir) {
            continue;
        }
        let nested = find_nested_git_repos(&repo_dir.join(&dir), &dir);
        if opted_in(&dir) {
            repos.extend(nested);
        } else {
            repos.extend(nested.into_iter().filter(|repo| opted_in(repo)));
        }
    }
    repos
}
