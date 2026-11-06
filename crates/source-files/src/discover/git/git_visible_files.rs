//! `git_visible_files`: the files git shows for a root, scoped, plus the project's forced-in files.

use std::fs;
use std::path::Path;

use crate::extract::discover::collect_git_files;
use crate::extract::discover::collect_included_files;
use crate::extract::discover::is_ignored_by_enclosing_repo;
use crate::extract::discover::optional_rules;
use crate::extract::discover::run_git;
use crate::extract::discover::UniquePaths;
use crate::extract::discover::{build_scope_ignore, ScanConfig};

/// The fork's `getGitVisibleFiles`: tracked and untracked-not-ignored files (every level's `.gitignore` respected,
/// embedded repos entered), filtered by `ScopeIgnore` so the built-in defaults apply to tracked files too and files
/// inside an embedded repo answer to that repo's rules; then the files `include` forces in. `None` when git does not
/// know `root`, when the repo above `root` ignores it, or when a git listing fails: the caller walks the directory.
pub(in crate::extract::discover) fn git_visible_files(root: &Path, config: &ScanConfig) -> Option<Vec<String>> {
    let top = run_git(root, &["rev-parse", "--show-toplevel"])?;
    // Compared canonically: git prints the real path, and `root` may reach it through a symlink.
    let same_root = fs::canonicalize(top.trim()).ok() == fs::canonicalize(root).ok();
    if !same_root && is_ignored_by_enclosing_repo(root) {
        return None;
    }
    let include_ignored = optional_rules(&config.include_ignored);
    let (mut files, mut embedded_roots) = (UniquePaths::default(), Vec::new());
    collect_git_files(root, "", &mut files, &mut embedded_roots, include_ignored.as_ref())?;
    let scope = build_scope_ignore(root, config, Some(&embedded_roots));
    let mut visible = UniquePaths::default();
    for file in files.order.into_iter().filter(|file| !scope.ignores(file)) {
        visible.insert(file);
    }
    for file in collect_included_files(root, config) {
        visible.insert(file);
    }
    Some(visible.order)
}
