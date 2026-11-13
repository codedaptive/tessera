//! The project's crates, read from its Cargo manifests (fork `frameworks/cargo-workspace.ts`'s manifest readers, and the
//! crate graph of `name-matcher.ts`): the workspace's members by crate name, each manifest's dependencies however they
//! are written, which project crates each depends on, and whether a `use` from a crate can name an item of another.
//! The manifests are not indexed files: they are read through the context. Scope and framework share one crate map
//! with five-level member expansion and Cargo glob matching (fork getCargoWorkspaceCrateMap, cargo-workspace.ts at
//! 4fdda779); `workspace_crate_map` serves the same map to callers outside the crate.

mod add_crate;
mod cargo_glob;
mod cargo_workspace_crate_map;
mod crate_dependency_dir;
mod dependency_kind;
mod expand_rust_members;
mod extract_quoted_values;
mod get_array_value;
mod get_section;
mod graph_build;
mod manifest_dependency;
mod parse_package_name;
mod parse_target_paths;
mod parse_workspace_members;
mod rust_crate;
mod rust_crate_dir_of;
mod rust_crate_graph;
mod rust_crate_graph_of;
mod rust_dependency_crates;
mod rust_manifest_dependencies;
mod rust_project_crates;
mod rust_target_paths;
mod rust_use_can_reach;
mod workspace_crate_map;

pub(crate) use cargo_workspace_crate_map::cargo_workspace_crate_map;
pub(crate) use rust_crate_dir_of::rust_crate_dir_of;
pub(crate) use rust_crate_graph::RustCrateGraph;
pub(crate) use rust_crate_graph_of::rust_crate_graph_of;
pub(crate) use rust_dependency_crates::rust_dependency_crates;
pub(crate) use rust_project_crates::rust_project_crates;
pub(crate) use rust_use_can_reach::rust_use_can_reach;
pub use workspace_crate_map::workspace_crate_map;

#[cfg(test)]
mod add_crate_tests;
#[cfg(test)]
mod cargo_workspace_crate_map_tests;
#[cfg(test)]
mod crate_dependency_dir_tests;
#[cfg(test)]
mod expand_rust_members_tests;
#[cfg(test)]
mod extract_quoted_values_tests;
#[cfg(test)]
mod get_array_value_tests;
#[cfg(test)]
mod get_section_tests;
#[cfg(test)]
mod parse_package_name_tests;
#[cfg(test)]
mod parse_target_paths_tests;
#[cfg(test)]
mod parse_workspace_members_tests;
#[cfg(test)]
mod rust_crate_dir_of_tests;
#[cfg(test)]
mod rust_crate_graph_of_tests;
#[cfg(test)]
mod rust_dependency_crates_tests;
#[cfg(test)]
mod rust_manifest_dependencies_tests;
#[cfg(test)]
mod rust_project_crates_tests;
#[cfg(test)]
mod rust_use_can_reach_tests;
#[cfg(test)]
mod workspace_crate_map_tests;
