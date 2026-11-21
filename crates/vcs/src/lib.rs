//! The version-control seam (R-24.5, S-98): the leaf crate that answers the questions Tessera asks the version
//! control system. It holds the trait `Vcs` (methods answering its questions, in neutral words) and its one
//! implementation, `GitVcs`, whose methods each make one to three bounded git calls (the spawn `git_run_with_input`,
//! `git_run` over it; `content_ids` up to two; `uncommitted_paths` up to three: status, top level, hash-object;
//! `own_repository` and `mid_rewrite` none, reading the files), with
//! `GitVcs`'s own git-only methods off the trait (`hooks_dir`, `release_tags`). It also holds that spawn: the call
//! (`git_output`, over `git_run`), the no-progress wait (`wait_bounded`, `read_child_activity`) and the environment
//! policy (`GitEnvPolicy`, `git_env_removes`), which `shared::git` re-exports. `shared::git`'s `git_common_dir` and
//! `git_worktree_root`, repo-state's worktree functions, index's git state and hooks, builder's `check_kit_releases`
//! and source-files' discovery call it.
//! Past the charter's 150 lines because it is the bridge of a flat crate: one declaration per file and nothing else.

mod change_kind;
mod changed_path;
mod changes;
mod changes_since;
mod child_activity;
mod dot_git_entry;
mod file_at_revision_reply;
mod fork_path_order;
mod git_changed_between;
mod git_changes;
mod git_common_ancestor;
mod git_content_ids;
mod git_dirty_paths;
mod git_env_policy;
mod git_env_removes;
mod git_file_at_revision;
mod git_files;
mod git_ignore_rule_files;
mod git_ignored_folders;
mod git_is_ignored;
mod git_mid_rewrite;
mod git_nested_repositories;
mod git_own_repository;
mod git_output;
mod git_reply;
mod git_resolve_revision;
mod git_revision;
mod git_revision_distance;
mod git_run;
mod git_run_with_input;
mod git_shared_store;
mod git_top_level;
mod git_sibling_working_copies;
mod git_tracked_changes;
mod git_uncommitted_paths;
mod git_untracked_folders;
mod git_vcs;
mod git_vcs_default;
mod git_vcs_hooks_dir;
mod git_vcs_release_tags;
mod git_vcs_vcs;
mod git_working_copy_root;
mod gitdir_target;
mod hash_ids_reply;
mod info_exclude_file;
mod is_option_like;
mod is_revision_id;
mod listed_entries;
mod optional_revision_reply;
mod own_repository;
mod parse_changes_status;
mod parse_name_status;
mod parse_porcelain_status;
mod parse_revision_count;
mod parse_staged_entries;
mod parse_worktree_list;
mod path_content;
mod path_contents_at;
mod path_of_bytes;
mod read_child_activity;
mod read_dot_git_entry;
mod release_tags_reply;
mod reply_bytes;
mod reply_error;
mod reply_line;
mod reply_text;
mod reply_utf8_line;
mod revision;
mod rule_files_in_order;
mod rule_files_reply;
mod sibling_working_copy;
mod staged_listing;
mod status_paths;
mod stdin_path_line;
mod top_level_line;
mod unhashed_content;
mod uncommitted_path;
mod vcs;
mod vcs_error;
mod vcs_error_display;
mod vcs_error_error;
mod wait_bounded;
mod working_copy_files;
pub use change_kind::ChangeKind;
pub use changed_path::ChangedPath;
pub use changes::Changes;
pub use changes_since::ChangesSince;
pub use child_activity::ChildActivity;
pub use git_env_policy::GitEnvPolicy;
pub use git_env_removes::git_env_removes;
pub use git_output::git_output;
pub use git_vcs::GitVcs;
pub use own_repository::OwnRepository;
pub use path_content::PathContent;
pub use read_child_activity::read_child_activity;
pub use revision::Revision;
pub use sibling_working_copy::SiblingWorkingCopy;
pub use uncommitted_path::UncommittedPath;
pub use vcs::Vcs;
pub use vcs_error::VcsError;
pub use wait_bounded::wait_bounded;
pub use working_copy_files::WorkingCopyFiles;
#[cfg(test)]
mod gitdir_target_tests;
#[cfg(test)]
mod git_mid_rewrite_tests;
#[cfg(test)]
mod git_own_repository_tests;
#[cfg(test)]
mod vcs_tests;
#[cfg(test)]
mod stdin_path_line_tests;
#[cfg(test)]
mod hash_ids_reply_tests;
#[cfg(test)]
mod unhashed_content_tests;
#[cfg(test)]
mod child_activity_tests;
#[cfg(test)]
mod git_env_policy_tests;
#[cfg(test)]
mod git_changed_between_tests;
#[cfg(test)]
mod git_revision_distance_tests;
#[cfg(test)]
mod listed_entries_tests;
#[cfg(test)]
mod parse_revision_count_tests;
#[cfg(test)]
mod release_tags_reply_tests;
#[cfg(test)]
mod info_exclude_file_tests;
#[cfg(test)]
mod read_dot_git_entry_tests;
#[cfg(test)]
mod rule_files_in_order_tests;
#[cfg(test)]
mod rule_files_reply_tests;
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
mod reply_utf8_line_tests;
#[cfg(test)]
mod vcs_error_display_tests;
#[cfg(test)]
mod is_option_like_tests;
#[cfg(test)]
mod optional_revision_reply_tests;
#[cfg(test)]
mod parse_changes_status_tests;
#[cfg(test)]
mod file_at_revision_reply_tests;
#[cfg(test)]
mod git_file_at_revision_tests;
#[cfg(test)]
mod top_level_line_tests;
#[cfg(test)]
mod status_paths_tests;
#[cfg(test)]
mod fork_path_order_tests;
#[cfg(test)]
mod reply_bytes_tests;
#[cfg(test)]
mod path_of_bytes_tests;
