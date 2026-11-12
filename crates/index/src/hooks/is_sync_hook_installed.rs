//! `is_sync_hook_installed`: whether the project's sync block is in any of the hooks, asked through a `Git`.

use std::path::Path;

use super::sync_hook_installed_in::sync_hook_installed_in;
use super::GitHookName;
use ::repo_state::{Git, GitAsVcs};

/// `sync_hook_installed_in` over `git`, with the hooks folder `git rev-parse --git-path hooks` reports.
/// Kept beside the Vcs entry points for callers outside sync until r24-vcs-sync-remove deletes it (S-102).
pub fn is_sync_hook_installed(git: &dyn Git, project_root: &Path, hooks: &[GitHookName]) -> bool {
    let bridge = GitAsVcs(git);
    sync_hook_installed_in(&bridge, project_root, bridge.hooks_dir(project_root).ok(), hooks)
}
