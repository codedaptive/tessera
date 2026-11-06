//! source-files's modules from the extract lane.

mod git;
mod ignore;
mod scan_config;
mod scan_directory;
mod scan_directory_with_options;
mod scan_skip_stats;
mod tally_skip;
mod walk;
pub use git::discover_embedded_repo_roots;
pub use git::find_unindexed_ignored_repos;
pub use git::include_ignored_pattern_for;
pub use ignore::build_default_ignore;
pub use ignore::build_scope_ignore;
pub use ignore::DefaultIgnore;
pub use ignore::ScopeIgnore;
pub use scan_config::ScanConfig;
pub use scan_directory::scan_directory;
pub use scan_directory_with_options::scan_directory_with_options;
pub use scan_skip_stats::ScanSkipStats;
pub use walk::is_codegraph_data_dir;
use tally_skip::tally_skip;
use git::classify_git_dir;
use git::collect_git_files;
use git::find_ignored_embedded_repos;
use git::find_nested_git_repos;
use git::git_visible_files;
use git::gitdir_target;
use git::gitlink_embedded_repo_skipped;
use git::is_ignored_by_enclosing_repo;
use git::is_whole_cwd_entry;
use git::list_git_ignored_directories;
use git::list_ignored_dirs;
use git::ls_files_staged;
use git::resolve_git_dir;
use git::run_git;
use git::staged_entries;
use git::GitDirKind;
use ignore::build_output_folder_under_src;
use ignore::default_ignore_patterns;
use ignore::defaults_only_ignore;
use ignore::optional_rules;
use ignore::read_git_exclude_extra_patterns;
use ignore::read_gitignore_patterns;
use ignore::JVM_BUILD_PACKAGE_DIRS;
use walk::collect_included_files;
use walk::include_static_roots;
use walk::normalize_path;
use walk::relative_path;
use walk::scan_directory_walk;
use walk::UniquePaths;
#[cfg(test)]
mod scan_config_tests;
#[cfg(test)]
mod scan_directory_tests;
#[cfg(test)]
mod scan_directory_with_options_tests;
#[cfg(test)]
mod tally_skip_tests;
