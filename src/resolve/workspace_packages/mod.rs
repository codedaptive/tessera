//! JS/TS workspace (monorepo) package resolution (fork `workspace-packages.ts`): the members of npm, yarn, bun and
//! pnpm workspaces, ohpm `file:` dependencies and npm path dependencies, and the rewrite of an import of one of them.

mod collect_path_deps;
mod compile_glob;
mod declared_entries;
mod directory_with_subpath;
mod expand_workspace_glob;
mod export_targets;
mod exported_targets;
mod glob_closure;
mod glob_segment;
mod glob_step;
mod load_workspace_packages;
mod longest_name;
mod match_package;
mod package_entries;
mod package_target;
mod parse_pnpm_packages;
mod path_deps;
mod read_npm_path_deps;
mod read_ohpm_file_deps;
mod read_ohpm_main;
mod read_package_entries;
mod read_package_name;
mod read_workspace_globs;
mod resolve_workspace_import;
mod workspace_fingerprint;
mod workspace_glob_matches;
mod workspace_import_targets;
mod workspace_package_dir_of;
mod workspace_packages;
mod workspace_targets_of;

pub(crate) use expand_workspace_glob::expand_workspace_glob;
pub use load_workspace_packages::load_workspace_packages;
pub use package_entries::PackageEntries;
pub use resolve_workspace_import::resolve_workspace_import;
pub use workspace_fingerprint::workspace_fingerprint;
pub use workspace_import_targets::WorkspaceImportTargets;
pub use workspace_package_dir_of::workspace_package_dir_of;
pub use workspace_packages::WorkspacePackages;
pub use workspace_targets_of::workspace_targets_of;

#[cfg(test)]
mod declared_entries_tests;
#[cfg(test)]
mod export_targets_tests;
#[cfg(test)]
mod exported_targets_tests;
#[cfg(test)]
mod load_workspace_packages_tests;
#[cfg(test)]
mod longest_name_tests;
#[cfg(test)]
mod match_package_tests;
#[cfg(test)]
mod package_target_tests;
#[cfg(test)]
mod parse_pnpm_packages_tests;
#[cfg(test)]
mod read_npm_path_deps_tests;
#[cfg(test)]
mod read_ohpm_file_deps_tests;
#[cfg(test)]
mod read_ohpm_main_tests;
#[cfg(test)]
mod resolve_workspace_import_tests;
#[cfg(test)]
mod workspace_fingerprint_tests;
#[cfg(test)]
mod workspace_package_dir_of_tests;
#[cfg(test)]
mod workspace_targets_of_tests;
