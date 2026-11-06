//! resolve-base's modules from the resolve lane.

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
