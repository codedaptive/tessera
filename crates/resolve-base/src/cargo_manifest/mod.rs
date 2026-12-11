//! Cargo manifest readers (fork `frameworks/cargo-workspace.ts` and `name-matcher.ts` at 4fdda779): a manifest's
//! sections, package name, `[lib]` name and crate name (the `[lib]` name, else the package name with `-` as `_`),
//! target paths and dependencies however they are written, a workspace's members expanded with Cargo glob matching,
//! and the workspace's crate map keyed by crate name. The manifests are not indexed files: they are read through the
//! resolution context.

mod cargo_glob;
mod dependency_kind;
mod expand_rust_members;
mod extract_quoted_values;
mod get_array_value;
mod get_section;
mod manifest_dependency;
mod parse_crate_name;
mod parse_lib_name;
mod parse_package_name;
mod parse_target_paths;
mod parse_workspace_members;
mod read_cargo_crate_map;
mod rust_manifest_dependencies;
mod rust_target_paths;
pub use dependency_kind::DependencyKind;
pub use manifest_dependency::ManifestDependency;
pub use parse_crate_name::parse_crate_name;
pub use parse_lib_name::parse_lib_name;
pub use parse_package_name::parse_package_name;
pub use parse_target_paths::parse_target_paths;
pub(crate) use parse_workspace_members::parse_workspace_members;
pub use read_cargo_crate_map::read_cargo_crate_map;
pub use rust_manifest_dependencies::rust_manifest_dependencies;
pub use rust_target_paths::RustTargetPaths;
#[cfg(test)]
mod expand_rust_members_tests;
#[cfg(test)]
mod extract_quoted_values_tests;
#[cfg(test)]
mod get_array_value_tests;
#[cfg(test)]
mod get_section_tests;
#[cfg(test)]
mod parse_lib_name_tests;
#[cfg(test)]
mod parse_crate_name_tests;
#[cfg(test)]
mod parse_package_name_tests;
#[cfg(test)]
mod parse_target_paths_tests;
#[cfg(test)]
mod parse_workspace_members_tests;
#[cfg(test)]
mod read_cargo_crate_map_tests;
#[cfg(test)]
mod rust_manifest_dependencies_tests;
