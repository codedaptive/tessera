//! The version-control seam (R-24.5, S-89): the leaf crate that answers the questions Tessera asks the version
//! control system. It holds the trait `Vcs` (one method per question, in neutral words) and its one
//! implementation, `GitVcs`, whose methods each make one to three bounded git calls (the spawn `git_run`). It also
//! holds that spawn: the call (`git_output`, over `git_run`), the no-progress wait (`wait_bounded`,
//! `read_child_activity`) and the environment policy (`GitEnvPolicy`, `git_env_removes`), which `shared::git`
//! re-exports. No crate calls `Vcs` yet; the other crates spawn git themselves.

mod change_kind;
mod changed_path;
mod child_activity;
mod git_changed_between;
mod git_dirty_paths;
mod git_env_policy;
mod git_env_removes;
mod git_files;
mod git_is_ignored;
mod git_nested_repositories;
mod git_output;
mod git_reply;
mod git_revision;
mod git_run;
mod git_shared_store;
mod git_sibling_working_copies;
mod git_vcs;
mod git_vcs_default;
mod git_vcs_hooks_dir;
mod git_vcs_vcs;
mod git_working_copy_root;
mod is_revision_id;
mod parse_name_status;
mod parse_porcelain_status;
mod parse_staged_entries;
mod parse_worktree_list;
mod read_child_activity;
mod reply_error;
mod reply_line;
mod reply_text;
mod revision;
mod sibling_working_copy;
mod staged_listing;
mod vcs;
mod vcs_error;
mod vcs_error_display;
mod vcs_error_error;
mod wait_bounded;
mod working_copy_files;
pub use change_kind::ChangeKind;
pub use changed_path::ChangedPath;
pub use child_activity::ChildActivity;
pub use git_env_policy::GitEnvPolicy;
pub use git_env_removes::git_env_removes;
pub use git_output::git_output;
pub use git_vcs::GitVcs;
pub use read_child_activity::read_child_activity;
pub use revision::Revision;
pub use sibling_working_copy::SiblingWorkingCopy;
pub use vcs::Vcs;
pub use vcs_error::VcsError;
pub use wait_bounded::wait_bounded;
pub use working_copy_files::WorkingCopyFiles;
#[cfg(test)]
mod child_activity_tests;
#[cfg(test)]
mod git_env_policy_tests;
#[cfg(test)]
mod git_changed_between_tests;
#[cfg(test)]
mod git_env_removes_tests;
#[cfg(test)]
mod git_vcs_default_tests;
#[cfg(test)]
mod is_revision_id_tests;
#[cfg(test)]
mod parse_name_status_tests;
#[cfg(test)]
mod parse_porcelain_status_tests;
#[cfg(test)]
mod parse_staged_entries_tests;
#[cfg(test)]
mod parse_worktree_list_tests;
#[cfg(test)]
mod reply_error_tests;
#[cfg(test)]
mod reply_line_tests;
#[cfg(test)]
mod reply_text_tests;
#[cfg(test)]
mod vcs_error_display_tests;
