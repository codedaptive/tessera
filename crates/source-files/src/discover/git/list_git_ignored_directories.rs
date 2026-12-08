//! `list_git_ignored_directories`: the ignored, untracked folders git reports for a root.

use std::path::Path;

use crate::discover::normalize_path;
use ccvcslib::{GitVcs, Vcs};

/// The fork's `listGitIgnoredDirectories`: the collapsed ignored entries git lists in `root` (`ignored_folders`),
/// each relative to `root` (also when `root` is a subfolder of the repo) with a trailing slash, an ignored file's too.
/// `ScopeIgnore` uses them as literal paths, so nested `.gitignore` effects prune the same folders the indexer skips,
/// and `git_visible_files` reads them for its ignored tally. The
/// whole-directory entry is left out; any failure gives none.
pub(in crate::discover) fn list_git_ignored_directories(root: &Path) -> Vec<String> {
    let Ok(entries) = GitVcs::default().ignored_folders(root) else {
        return Vec::new();
    };
    entries
        .iter()
        .map(|raw| {
            let entry = normalize_path(raw);
            if entry.ends_with('/') { entry } else { format!("{entry}/") }
        })
        .collect()
}
