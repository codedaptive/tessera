//! `remove_git_sync_hook`: take the project's sync block out of a repository's hooks.

use std::path::Path;

use super::block_owner::BlockOwner;
use super::block_roots::block_roots;
use super::git_hooks_dir::git_hooks_dir;
use super::is_effectively_empty::is_effectively_empty;
use super::strip_marker_blocks::strip_marker_blocks;
use super::write_hook::write_hook;
use super::{GitHookName, GitHookResult};
use ::repo_state::Git;

/// The fork's `removeGitSyncHook`: strips only the project's own blocks; deletes a hook left with nothing but a
/// shebang, and otherwise rewrites the rest of it untouched. `installed` lists the hooks a block was removed from.
pub fn remove_git_sync_hook(git: &dyn Git, project_root: &Path, hooks: &[GitHookName]) -> GitHookResult {
    let Some(hooks_dir) = git_hooks_dir(git, project_root) else {
        return GitHookResult { skipped: Some("not a git repository".into()), ..GitHookResult::default() };
    };
    let owner = BlockOwner::new(git, project_root);
    let mut result = GitHookResult { hooks_dir: Some(hooks_dir.clone()), ..GitHookResult::default() };
    for &hook in hooks {
        let file = hooks_dir.join(hook.as_str());
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let original = String::from_utf8_lossy(&bytes).into_owned();
        if !block_roots(&original).iter().any(|root| owner.owns(root.as_deref())) {
            continue;
        }
        let stripped = strip_marker_blocks(&original, &owner);
        let done = if is_effectively_empty(&stripped) {
            std::fs::remove_file(&file)
        } else {
            write_hook(&file, &format!("{}\n", stripped.trim_end()))
        };
        if done.is_ok() {
            result.installed.push(hook);
        }
    }
    result
}
