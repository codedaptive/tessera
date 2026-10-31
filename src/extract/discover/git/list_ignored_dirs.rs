//! `list_ignored_dirs`: a repo's gitignored folders.

use std::path::Path;

use crate::extract::discover::is_whole_cwd_entry;
use crate::extract::discover::run_git;

/// The fork's `listIgnoredDirs`: the gitignored folders of the repo at `repo_dir`, collapsed and trailing-slashed,
/// relative to it. Every other `git ls-files` mode is blind to them, and in a multi-repo workspace they are exactly
/// where the child repos live. Any failure gives none.
pub(in crate::extract::discover) fn list_ignored_dirs(repo_dir: &Path) -> Vec<String> {
    let Some(out) = run_git(repo_dir, &["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"]) else {
        return Vec::new();
    };
    out.split('\0').filter(|entry| entry.ends_with('/') && !is_whole_cwd_entry(entry)).map(str::to_string).collect()
}
