//! The version-control seam of repo-state: `::vcs`'s `Vcs` and `GitVcs`, re-exported for the crates above, which
//! the worktree functions take; and, for tests, `FakeVcs` and the test-folder support (`TestDir`, `temp_dir`). The
//! path helpers (`canonical_path`, `nearest_existing_directory`) and the environment rule (`git_env_removes`) are
//! `::shared::git`'s, used as they are.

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
