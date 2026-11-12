//! The version-control seam (R-24.5, S-89): the leaf crate meant to own every question Tessera asks the version
//! control system. Today only `shared::git` calls it; `repo-state` and `source-files` still spawn git themselves
//! until they move onto it. It holds the bounded git spawn moved from `shared::git`: the call (`git_output`), the
//! no-progress wait (`wait_bounded`, `read_child_activity`) and the environment policy (`GitEnvPolicy`,
//! `git_env_removes`). `shared::git` re-exports them so existing callers are unchanged.

mod child_activity;
mod git_env_policy;
mod git_env_removes;
mod git_output;
mod read_child_activity;
mod wait_bounded;
pub use child_activity::ChildActivity;
pub use git_env_policy::GitEnvPolicy;
pub use git_env_removes::git_env_removes;
pub use git_output::git_output;
pub use read_child_activity::read_child_activity;
pub use wait_bounded::wait_bounded;
#[cfg(test)]
mod child_activity_tests;
#[cfg(test)]
mod git_env_policy_tests;
#[cfg(test)]
mod git_env_removes_tests;
