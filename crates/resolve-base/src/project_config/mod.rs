//! What a resolver run reads once about the project: its aliases, its workspace packages, its manifests and its C/C++
//! include directories. The fork keeps these on its resolution context; here they live in a `ProjectConfig` the import
//! resolver owns.

mod aliases;
mod cpp_compile_db_files;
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
pub(crate) use cpp_compile_db_files::CPP_COMPILE_DB_FILES;
pub use project_config::ProjectConfig;
pub(crate) use read_compile_db_include_dirs::read_compile_db_include_dirs;
#[cfg(test)]
mod cpp_compile_db_files_tests;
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
