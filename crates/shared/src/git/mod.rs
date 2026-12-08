//! Shared path and git helpers: canonical spellings of a directory; `default_vcs`, the one choice of which `Vcs` the
//! program uses, and `default_vcs_under`, the same choice under a caller's `CallControl`; `git_common_dir`, which asks
//! that `Vcs` for a directory's shared store; `git_root_by_stat`, which asks it for the nearest repository root from
//! the file system alone and spawns no git; `working_copy_root`, which asks the caller's `Vcs` for a directory's
//! working-copy root; and `git_worktree_root`, which asks ccvcslib's `GitVcs` under the caller's `GitEnvPolicy`. Every
//! version-control question goes through ccvcslib; `Vcs` is re-exported so callers name the trait through shared, and
//! `GitEnvPolicy` for `git_worktree_root`'s callers.

pub mod canonical_path;
pub mod canonical_with_missing_tail;
pub mod default_vcs;
pub mod default_vcs_under;
pub mod git_common_dir;
pub mod git_root_by_stat;
pub mod git_worktree_root;
pub mod is_same_or_below;
pub mod nearest_existing_directory;
pub mod resolve_path;
pub mod working_copy_root;
pub use canonical_path::canonical_path;
pub use canonical_with_missing_tail::canonical_with_missing_tail;
pub use ccvcslib::GitEnvPolicy;
pub use ccvcslib::Vcs;
pub use default_vcs::default_vcs;
pub use default_vcs_under::default_vcs_under;
pub use git_common_dir::git_common_dir;
pub use git_root_by_stat::git_root_by_stat;
pub use git_worktree_root::git_worktree_root;
pub use is_same_or_below::is_same_or_below;
pub use nearest_existing_directory::nearest_existing_directory;
pub use resolve_path::resolve_path;
pub use working_copy_root::working_copy_root;
#[cfg(test)]
mod canonical_path_tests;
#[cfg(test)]
mod canonical_with_missing_tail_tests;
#[cfg(test)]
mod default_vcs_tests;
#[cfg(test)]
mod default_vcs_under_tests;
#[cfg(test)]
mod git_root_by_stat_tests;
#[cfg(test)]
mod is_same_or_below_tests;
#[cfg(test)]
mod nearest_existing_directory_tests;
#[cfg(test)]
mod resolve_path_tests;
#[cfg(test)]
mod working_copy_root_tests;
