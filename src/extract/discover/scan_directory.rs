//! `scan_directory`: the source files to index below a root.

use std::path::Path;

use crate::extract::discover::git_visible_files;
use crate::extract::discover::scan_directory_walk;
use crate::extract::discover::ScanConfig;
use crate::extract::is_source_file;

/// The fork's `scanDirectory`: root-relative, `/`-separated paths of the files to index. When git knows `root`, the
/// files it shows (tracked, and untracked but not ignored, at every level; embedded repos, active submodules and
/// unexpanded gitlinks entered; nested worktrees skipped) within the workspace scope, plus what `include` forces in,
/// kept when `is_source_file` says so. Otherwise, or when a git listing fails, a directory walk that applies the
/// same defaults, every folder's `.gitignore`, and the root repo's `info/exclude` and `core.excludesFile`.
pub fn scan_directory(root: &Path, config: &ScanConfig) -> Vec<String> {
    match git_visible_files(root, config) {
        Some(files) => files
            .into_iter()
            .filter(|file| is_source_file(file, Some(&config.overrides), Some(root)))
            .collect(),
        None => scan_directory_walk(root, config),
    }
}
