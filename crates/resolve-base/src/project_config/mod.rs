//! What a resolver run reads once about the project: its aliases, its workspace packages, its manifests and its C/C++
//! include directories. The fork keeps these on its resolution context; here they live in a `ProjectConfig` the import
//! resolver owns.

mod aliases;
mod cpp_include_dirs;
mod is_declared_package;
mod manifest_scope;
mod nearest_aliases;
mod node_builtins;
mod project_config;
mod read_compile_db_include_dirs;
mod read_manifest_scope;
mod relative_to_root;
mod shlex_split;
mod workspace;
pub use project_config::ProjectConfig;
#[cfg(test)]
mod cpp_include_dirs_tests;
#[cfg(test)]
mod is_declared_package_tests;
#[cfg(test)]
mod project_config_tests;
#[cfg(test)]
mod read_compile_db_include_dirs_tests;
#[cfg(test)]
mod relative_to_root_tests;
#[cfg(test)]
mod shlex_split_tests;
