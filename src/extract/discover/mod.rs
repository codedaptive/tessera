//! File discovery for a repo root, the discovery half of the fork's `src/extraction/index.ts`: `git ls-files` plus
//! untracked-not-ignored files, the built-in ignore set, `.gitignore` at every level, git's `info/exclude` and
//! `core.excludesFile`, the project's include and exclude patterns, embedded repos, gitlinks and worktrees, build
//! output below `src/`, and a directory walk when git does not list the root. Patterns match as the fork's npm
//! `ignore` matcher does on these points: case-insensitively, braces literal, and a path under an ignored folder
//! stays ignored.
//!
//! `ignore/` composes discovery rules using `crate::shared::GitignoreRules`, the generic pattern matcher;
//! `git/` holds the git-backed listing, `walk/` the directory walk and path helpers. Discovery's crate-internal
//! items are brought in here so each file names them by one path, `crate::extract::discover::<item>`.
//! `is_codegraph_data_dir` is public, as `crate::extract::is_codegraph_data_dir`, for sync's watcher.

mod git;
mod ignore;
mod scan_config;
mod scan_directory;
mod scan_directory_with_options;
mod scan_skip_stats;
mod tally_skip;
mod walk;

pub use git::{discover_embedded_repo_roots, find_unindexed_ignored_repos, include_ignored_pattern_for};
pub use ignore::{build_default_ignore, build_scope_ignore, DefaultIgnore, ScopeIgnore};
pub use scan_config::ScanConfig;
pub use scan_directory::scan_directory;
pub use scan_directory_with_options::scan_directory_with_options;
pub use scan_skip_stats::ScanSkipStats;
pub use walk::is_codegraph_data_dir;

use tally_skip::tally_skip;

use git::{
    classify_git_dir, collect_git_files, find_ignored_embedded_repos, find_nested_git_repos, git_visible_files,
    gitdir_target, gitlink_embedded_repo_skipped, is_ignored_by_enclosing_repo, is_whole_cwd_entry,
    list_git_ignored_directories, list_ignored_dirs, ls_files_staged, resolve_git_dir, run_git, staged_entries,
    GitDirKind,
};
use ignore::{
    build_output_folder_under_src, default_ignore_patterns, defaults_only_ignore, optional_rules,
    read_git_exclude_extra_patterns, read_gitignore_patterns, JVM_BUILD_PACKAGE_DIRS,
};
use walk::{
    collect_included_files, include_static_roots, normalize_path, relative_path, scan_directory_walk, UniquePaths,
};

#[cfg(test)]
mod scan_config_tests;
#[cfg(test)]
mod scan_directory_tests;
#[cfg(test)]
mod scan_directory_with_options_tests;
#[cfg(test)]
mod tally_skip_tests;
