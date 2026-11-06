//! Project-path resolution for index commands.

pub mod resolve_project_path;
pub use resolve_project_path::resolve_project_path;
#[cfg(test)]
mod resolve_project_path_tests;
