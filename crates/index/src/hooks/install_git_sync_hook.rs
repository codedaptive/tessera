//! `install_git_sync_hook`: install or update the sync block in a repository's hooks, asked through a `Git`.

use std::path::Path;

use super::install_sync_hook_in::install_sync_hook_in;
use super::{GitHookName, GitHookResult};
use ::repo_state::{Git, GitAsVcs};

/// `install_sync_hook_in` over `git`, with the hooks folder `git rev-parse --git-path hooks` reports.
/// Kept beside the Vcs entry points for callers outside sync until r24-vcs-sync-remove deletes it (S-102).
pub fn install_git_sync_hook(git: &dyn Git, project_root: &Path, hooks: &[GitHookName]) -> GitHookResult {
    let bridge = GitAsVcs(git);
    install_sync_hook_in(&bridge, project_root, bridge.hooks_dir(project_root).ok(), hooks)
}
