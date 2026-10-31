//! The git seam: the `Git` trait every git call of the sync module goes through, and its real implementation. The
//! path helpers git callers need (`canonical_path`, `nearest_existing_directory`) and the environment rule
//! (`git_env_removes`) are `crate::server::git`'s, used as they are.

mod git;
mod git_answer;
mod git_answer_stdout;
mod system_git;
mod system_git_run;

pub use git::Git;
pub use git_answer::GitAnswer;
pub use system_git::SystemGit;

#[cfg(test)]
pub(crate) mod fake_git;

#[cfg(test)]
mod git_answer_stdout_tests;
#[cfg(test)]
mod system_git_run_tests;
