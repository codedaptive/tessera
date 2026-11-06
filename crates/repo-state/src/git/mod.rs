//! The git seam: the `Git` trait every git call of the sync module goes through, and its real implementation. The
//! path helpers git callers need (`canonical_path`, `nearest_existing_directory`) and the environment rule
//! (`git_env_removes`) are `::shared::git`'s, used as they are.

mod git;
mod git_answer;
mod git_answer_stdout;
mod system_git;
mod system_git_run;
mod system_git_run_within;
pub use git::Git;
pub use git_answer::GitAnswer;
pub use system_git::SystemGit;
#[cfg(any(test, feature = "test-support"))]
pub mod fake_git;
#[cfg(any(test, feature = "test-support"))]
pub mod test_dir;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use test_dir::TestDir;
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
mod git_answer_stdout_tests;
#[cfg(test)]
mod system_git_run_tests;
#[cfg(test)]
mod system_git_run_within_tests;
