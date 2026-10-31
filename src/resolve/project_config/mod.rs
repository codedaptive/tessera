//! What a resolver run reads once about the project: its aliases, its workspace packages and its manifests. The fork
//! keeps these on its resolution context; here they live in a `ProjectConfig` the import resolver owns.

mod aliases;
mod is_declared_package;
mod manifest_scope;
mod nearest_aliases;
mod node_builtins;
mod project_config;
mod read_manifest_scope;
mod workspace;

pub use project_config::ProjectConfig;

#[cfg(test)]
mod is_declared_package_tests;
#[cfg(test)]
mod project_config_tests;
