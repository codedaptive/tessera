//! `resolve_git_dir`: a checkout's git directory.

use std::fs;
use std::path::{Path, PathBuf};

use crate::extract::discover::gitdir_target;

/// The fork's `resolveGitDir`: `repo_root/.git` when it is a directory, the target of a `.git` pointer file
/// (relative targets resolved against `repo_root`), or `None` when `repo_root` has no `.git` of its own.
pub(in crate::extract::discover) fn resolve_git_dir(repo_root: &Path) -> Option<PathBuf> {
    let git_path = repo_root.join(".git");
    let metadata = fs::metadata(&git_path).ok()?;
    if metadata.is_dir() {
        return Some(git_path);
    }
    if !metadata.is_file() {
        return None;
    }
    let text = fs::read_to_string(&git_path).ok()?;
    Some(repo_root.join(gitdir_target(&text)?))
}
