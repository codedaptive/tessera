//! `is_git_repo`: whether a project is inside a git working tree.

use std::path::Path;

use ::repo_state::Git;
use ::repo_state::GitAnswer;

/// The fork's `isGitRepo`: `git rev-parse --is-inside-work-tree` says `true`. False when git is missing or the path
/// is not in a repository.
pub fn is_git_repo(git: &dyn Git, project_root: &Path) -> bool {
    matches!(git.run(project_root, &["rev-parse", "--is-inside-work-tree"]), GitAnswer::Ok(out) if out == "true")
}
