//! The version-control seam of repo-state: `::vcs`'s `Vcs` and `GitVcs`, re-exported for the crates above, which
//! the worktree functions take; the older `Git` trait and its `SystemGit`, kept for callers outside sync until
//! r24-vcs-sync-remove (S-102); and `GitAsVcs`, which lets the remaining `&dyn Git` entry points ask through a
//! `Vcs`. The path helpers (`canonical_path`, `nearest_existing_directory`) and the environment rule
//! (`git_env_removes`) are `::shared::git`'s, used as they are.

mod git;
mod git_answer;
mod git_answer_stdout;
mod git_as_vcs;
mod git_as_vcs_ask;
mod git_as_vcs_hooks_dir;
mod git_as_vcs_vcs;
mod system_git;
mod system_git_run;
mod system_git_run_within;
mod system_git_vcs;
pub use git::Git;
pub use git_answer::GitAnswer;
pub use git_as_vcs::GitAsVcs;
pub use system_git::SystemGit;
pub use ::vcs::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
#[cfg(any(test, feature = "test-support"))]
pub mod fake_git;
#[cfg(any(test, feature = "test-support"))]
pub mod fake_vcs;
#[cfg(any(test, feature = "test-support"))]
mod fake_vcs_default;
#[cfg(any(test, feature = "test-support"))]
mod fake_vcs_vcs;
#[cfg(any(test, feature = "test-support"))]
pub mod test_dir;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use test_dir::TestDir;
#[cfg(any(test, feature = "test-support"))]
mod temp_dir;
#[cfg(any(test, feature = "test-support"))]
pub use temp_dir::temp_dir;
#[cfg(any(test, feature = "test-support"))]
mod test_dir_deref;
#[cfg(any(test, feature = "test-support"))]
mod test_dir_as_ref;
#[cfg(any(test, feature = "test-support"))]
mod test_dir_subdir;
#[cfg(test)]
mod test_dir_tests;
#[cfg(test)]
mod test_dir_as_ref_tests;
#[cfg(test)]
mod test_dir_deref_tests;
#[cfg(test)]
mod test_dir_subdir_tests;
#[cfg(test)]
mod git_as_vcs_ask_tests;
#[cfg(test)]
mod git_as_vcs_vcs_tests;
#[cfg(test)]
mod git_as_vcs_hooks_dir_tests;
#[cfg(test)]
mod git_answer_stdout_tests;
#[cfg(test)]
mod system_git_run_tests;
#[cfg(test)]
mod system_git_run_within_tests;
