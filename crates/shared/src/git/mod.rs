//! Path and git helpers shared by the lanes: canonical spellings of a directory, and the bounded git calls that find
//! a directory's working-tree root and git common dir. Moved from src/server/git when sync needed them too (charter
//! rule 6); the server lane deletes its copy and repoints to this one.

mod canonical_path;
mod canonical_with_missing_tail;
mod child_activity;
mod git_common_dir;
mod git_env_policy;
mod git_env_removes;
mod git_output;
mod git_worktree_root;
mod is_same_or_below;
mod nearest_existing_directory;
mod read_child_activity;
mod resolve_path;
mod wait_bounded;

pub use canonical_path::canonical_path;
pub use canonical_with_missing_tail::canonical_with_missing_tail;
pub use child_activity::ChildActivity;
pub use git_common_dir::git_common_dir;
pub use git_env_policy::GitEnvPolicy;
pub use git_env_removes::git_env_removes;
pub use git_output::git_output;
pub use git_worktree_root::git_worktree_root;
pub use is_same_or_below::is_same_or_below;
pub use nearest_existing_directory::nearest_existing_directory;
pub use read_child_activity::read_child_activity;
pub use resolve_path::resolve_path;
pub use wait_bounded::wait_bounded;

#[cfg(test)]
mod canonical_path_tests;
#[cfg(test)]
mod canonical_with_missing_tail_tests;
#[cfg(test)]
mod child_activity_tests;
#[cfg(test)]
mod git_common_dir_tests;
#[cfg(test)]
mod git_env_policy_tests;
#[cfg(test)]
mod git_env_removes_tests;
#[cfg(test)]
mod git_output_tests;
#[cfg(test)]
mod git_worktree_root_tests;
#[cfg(test)]
mod is_same_or_below_tests;
#[cfg(test)]
mod nearest_existing_directory_tests;
#[cfg(test)]
mod read_child_activity_tests;
#[cfg(test)]
mod resolve_path_tests;
#[cfg(test)]
mod wait_bounded_tests;
