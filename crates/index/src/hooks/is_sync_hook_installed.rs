//! `is_sync_hook_installed`: whether the project's sync block is in any of the hooks.

use std::path::Path;

use super::block_owner::BlockOwner;
use super::block_roots::block_roots;
use super::git_hooks_dir::git_hooks_dir;
use super::GitHookName;
use ::repo_state::Git;

/// The fork's `isSyncHookInstalled`: some hook in `hooks` holds a block this project owns (a block for another root
/// does not count).
pub fn is_sync_hook_installed(git: &dyn Git, project_root: &Path, hooks: &[GitHookName]) -> bool {
    let Some(hooks_dir) = git_hooks_dir(git, project_root) else {
        return false;
    };
    let owner = BlockOwner::new(git, project_root);
    hooks.iter().any(|hook| {
        let Ok(bytes) = std::fs::read(hooks_dir.join(hook.as_str())) else {
            return false;
        };
        block_roots(&String::from_utf8_lossy(&bytes)).iter().any(|root| owner.owns(root.as_deref()))
    })
}
