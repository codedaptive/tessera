//! Shared path and git helpers: canonical spellings of a directory, the two git helpers that find a
//! directory's working-tree root and git common dir by asking the `vcs` crate's `GitVcs`, and a stat-only lookup
//! of the nearest `.git` that spawns no git. The git spawn helpers are re-exported from `vcs`, so callers'
//! `::shared::git::` paths are unchanged.

pub mod canonical_path;
pub mod canonical_with_missing_tail;
pub mod git_common_dir;
pub mod git_root_by_stat;
pub mod git_worktree_root;
pub mod is_same_or_below;
pub mod nearest_existing_directory;
pub mod resolve_path;
pub use canonical_path::canonical_path;
pub use canonical_with_missing_tail::canonical_with_missing_tail;
pub use git_common_dir::git_common_dir;
pub use git_root_by_stat::git_root_by_stat;
pub use git_worktree_root::git_worktree_root;
pub use is_same_or_below::is_same_or_below;
pub use nearest_existing_directory::nearest_existing_directory;
pub use resolve_path::resolve_path;
pub use vcs::{
    git_env_removes, git_output, read_child_activity, wait_bounded, ChildActivity, GitEnvPolicy,
};
#[cfg(test)]
mod canonical_path_tests;
#[cfg(test)]
mod canonical_with_missing_tail_tests;
#[cfg(test)]
mod git_root_by_stat_tests;
#[cfg(test)]
mod is_same_or_below_tests;
#[cfg(test)]
mod nearest_existing_directory_tests;
#[cfg(test)]
mod resolve_path_tests;
