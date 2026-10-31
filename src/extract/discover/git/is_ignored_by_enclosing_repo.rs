//! `is_ignored_by_enclosing_repo`: whether the repo a folder sits in ignores the folder itself.

use std::path::Path;

use crate::extract::discover::run_git;

/// The fork's `isIgnoredByEnclosingRepo`: `git check-ignore -q <root>` succeeds. Git then lists nothing inside
/// `root`, so the git listing steps aside for the directory walk. Asked only of a folder below its repo's root.
pub(in crate::extract::discover) fn is_ignored_by_enclosing_repo(root: &Path) -> bool {
    let absolute = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
    run_git(root, &["check-ignore", "-q", &absolute.to_string_lossy()]).is_some()
}
