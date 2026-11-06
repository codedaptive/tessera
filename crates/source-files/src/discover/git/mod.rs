//! Discovery through git: the listings, embedded repos, gitlinks, submodules and worktrees, and the
//! git-visible file set.

mod classify_git_dir;
mod collect_git_files;
mod discover_embedded_repo_roots;
mod find_ignored_embedded_repos;
mod find_nested_git_repos;
mod find_unindexed_ignored_repos;
mod git_dir_kind;
mod git_visible_files;
mod gitdir_line;
mod gitlink_embedded_repo_skipped;
mod include_ignored_pattern_for;
mod is_ignored_by_enclosing_repo;
mod is_whole_cwd_entry;
mod list_git_ignored_directories;
mod list_ignored_dirs;
mod ls_files_staged;
mod resolve_git_dir;
mod run_git;
mod staged_entries;

pub(in crate::extract::discover) use classify_git_dir::classify_git_dir;
pub(in crate::extract::discover) use collect_git_files::collect_git_files;
pub use discover_embedded_repo_roots::discover_embedded_repo_roots;
pub(in crate::extract::discover) use find_ignored_embedded_repos::find_ignored_embedded_repos;
pub(in crate::extract::discover) use find_nested_git_repos::find_nested_git_repos;
pub use find_unindexed_ignored_repos::find_unindexed_ignored_repos;
pub(in crate::extract::discover) use git_dir_kind::GitDirKind;
pub(in crate::extract::discover) use git_visible_files::git_visible_files;
pub(in crate::extract::discover) use gitdir_line::gitdir_target;
pub(in crate::extract::discover) use gitlink_embedded_repo_skipped::gitlink_embedded_repo_skipped;
pub use include_ignored_pattern_for::include_ignored_pattern_for;
pub(in crate::extract::discover) use is_ignored_by_enclosing_repo::is_ignored_by_enclosing_repo;
pub(in crate::extract::discover) use is_whole_cwd_entry::is_whole_cwd_entry;
pub(in crate::extract::discover) use list_git_ignored_directories::list_git_ignored_directories;
pub(in crate::extract::discover) use list_ignored_dirs::list_ignored_dirs;
pub(in crate::extract::discover) use ls_files_staged::ls_files_staged;
pub(in crate::extract::discover) use resolve_git_dir::resolve_git_dir;
pub(in crate::extract::discover) use run_git::run_git;
pub(in crate::extract::discover) use staged_entries::staged_entries;

#[cfg(test)]
mod classify_git_dir_tests;
#[cfg(test)]
mod collect_git_files_tests;
#[cfg(test)]
mod discover_embedded_repo_roots_tests;
#[cfg(test)]
mod find_ignored_embedded_repos_tests;
#[cfg(test)]
mod find_nested_git_repos_tests;
#[cfg(test)]
mod find_unindexed_ignored_repos_tests;
#[cfg(test)]
mod git_dir_kind_tests;
#[cfg(test)]
mod git_visible_files_tests;
#[cfg(test)]
mod gitdir_line_tests;
#[cfg(test)]
mod gitlink_embedded_repo_skipped_tests;
#[cfg(test)]
mod include_ignored_pattern_for_tests;
#[cfg(test)]
mod is_ignored_by_enclosing_repo_tests;
#[cfg(test)]
mod is_whole_cwd_entry_tests;
#[cfg(test)]
mod list_git_ignored_directories_tests;
#[cfg(test)]
mod list_ignored_dirs_tests;
#[cfg(test)]
mod ls_files_staged_tests;
#[cfg(test)]
mod resolve_git_dir_tests;
#[cfg(test)]
mod run_git_tests;
#[cfg(test)]
mod staged_entries_tests;
