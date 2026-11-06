//! Git sync hooks, the fork's `src/sync/git-hooks.ts`: an opt-in alternative to the live watcher (off on WSL2
//! `/mnt` drives, see `watch_disabled_reason`) that refreshes the index after commit, merge and checkout. Each project
//! root gets its own marker-delimited block in each hook, and user content is never lost.

mod block_owner;
mod block_owner_new;
mod block_owner_owns;
mod block_roots;
mod default_sync_hooks;
mod git_hook_name;
mod git_hook_name_as_str;
mod git_hook_result;
mod git_hooks_dir;
mod hook_markers;
mod install_git_sync_hook;
mod is_effectively_empty;
mod is_git_repo;
mod is_shell_hook;
mod is_sync_hook_installed;
mod marker_block;
mod remove_git_sync_hook;
mod root_key;
mod strip_marker_blocks;
mod write_hook;

pub use default_sync_hooks::DEFAULT_SYNC_HOOKS;
pub use git_hook_name::GitHookName;
pub use git_hook_result::GitHookResult;
pub use install_git_sync_hook::install_git_sync_hook;
pub use is_git_repo::is_git_repo;
pub use is_sync_hook_installed::is_sync_hook_installed;
pub use remove_git_sync_hook::remove_git_sync_hook;

#[cfg(test)]
mod hooks_test_support;

#[cfg(test)]
mod block_owner_new_tests;
#[cfg(test)]
mod block_owner_owns_tests;
#[cfg(test)]
mod block_roots_tests;
#[cfg(test)]
mod git_hook_name_as_str_tests;
#[cfg(test)]
mod git_hooks_dir_tests;
#[cfg(test)]
mod install_git_sync_hook_tests;
#[cfg(test)]
mod is_effectively_empty_tests;
#[cfg(test)]
mod is_git_repo_tests;
#[cfg(test)]
mod is_shell_hook_tests;
#[cfg(test)]
mod is_sync_hook_installed_tests;
#[cfg(test)]
mod marker_block_tests;
#[cfg(test)]
mod remove_git_sync_hook_tests;
#[cfg(test)]
mod root_key_tests;
#[cfg(test)]
mod strip_marker_blocks_tests;
#[cfg(test)]
mod write_hook_tests;
