//! `list_ignored_dirs`: a repo's gitignored folders.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

/// The fork's `listIgnoredDirs`: the gitignored folders of the repo at `repo_dir`, collapsed and trailing-slashed,
/// relative to it. Every other `git ls-files` mode is blind to them, and in a multi-repo workspace they are exactly
/// where the child repos live. Any failure gives none.
pub(in crate::discover) fn list_ignored_dirs(repo_dir: &Path) -> Vec<String> {
    let Ok(entries) = GitVcs::default().ignored_folders(repo_dir) else {
        return Vec::new();
    };
    entries.into_iter().filter(|entry| entry.ends_with('/')).collect()
}
