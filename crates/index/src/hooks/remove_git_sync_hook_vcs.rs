//! `remove_git_sync_hook_vcs`: take the project's sync block out of a git repository's hooks.

use std::path::Path;

use super::remove_sync_hook_in::remove_sync_hook_in;
use super::{GitHookName, GitHookResult};
use ::repo_state::GitVcs;

/// `remove_sync_hook_in` over `git`, with the hooks folder `GitVcs::hooks_dir` reports; skipped when it has none.
pub fn remove_git_sync_hook_vcs(git: &GitVcs, project_root: &Path, hooks: &[GitHookName]) -> GitHookResult {
    remove_sync_hook_in(git, project_root, git.hooks_dir(project_root).ok(), hooks)
}
