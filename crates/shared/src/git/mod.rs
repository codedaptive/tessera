//! Shared path and git helpers: canonical spellings of a directory, the two git helpers that find a
//! directory's working-tree root and git common dir by asking ccvcslib's `GitVcs`, and a lookup of the nearest
//! repository root that asks ccvcslib from the file system alone and spawns no git. Every version-control question
//! goes through ccvcslib; `GitEnvPolicy` is ccvcslib's, re-exported for `git_worktree_root`'s callers.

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
pub use ccvcslib::GitEnvPolicy;
pub use git_common_dir::git_common_dir;
pub use git_root_by_stat::git_root_by_stat;
pub use git_worktree_root::git_worktree_root;
pub use is_same_or_below::is_same_or_below;
pub use nearest_existing_directory::nearest_existing_directory;
pub use resolve_path::resolve_path;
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
