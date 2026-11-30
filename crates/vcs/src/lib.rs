//! The version-control seam: the part of ccvcslib v0.2.1's public surface this workspace uses (the trait `Vcs`, its
//! implementation `GitVcs`, the environment policy `GitEnvPolicy` and the types the questions answer with,
//! `VcsError` and its `VcsFailure` among them), re-exported, plus this crate's own copy of the spawn kernel ccvcslib
//! keeps private: the spawn (`git_run`, `git_run_with_input`), the no-progress wait (`wait_bounded`,
//! `read_child_activity`) and the environment rule (`git_env_removes`), with the call `git_output` over the spawn.
//! tool-support calls `git_output` from here; `shared::git` re-exports the kernel's names, and server-host's hook
//! reads `git_env_removes` there.
//! The kernel stays here until those callers move onto ccvcslib; the crate is then removed.

mod child_activity;
mod git_env_removes;
mod git_output;
mod git_reply;
mod git_run;
mod git_run_with_input;
mod read_child_activity;
mod wait_bounded;
pub use ccvcslib::{
    ChangeKind, ChangedPath, Changes, ChangesSince, GitEnvPolicy, GitVcs, OwnRepository,
    PathContent, Revision, SiblingWorkingCopy, UncommittedPath, Vcs, VcsError, VcsFailure,
    WorkingCopyFiles,
};
pub use child_activity::ChildActivity;
pub use git_env_removes::git_env_removes;
pub use git_output::git_output;
pub use read_child_activity::read_child_activity;
pub use wait_bounded::wait_bounded;
#[cfg(test)]
mod child_activity_tests;
#[cfg(test)]
mod git_env_removes_tests;
