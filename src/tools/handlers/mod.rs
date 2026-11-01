//! The tool handlers: each tool's answer as a plain function of the open project (`crate::tools::project`) and the
//! call's arguments, with its MCP definition. The registry (`crate::tools::registry`) serves them through the
//! server's `Tool`. The pieces every handler shares (the read-only annotations, the `projectPath` property, the
//! error answers) are here.

pub mod files;
pub mod status;

mod error_result;
mod project_path_property;
mod read_only_annotations;
mod tool_failure;

pub use error_result::error_result;
pub use project_path_property::project_path_property;
pub use read_only_annotations::read_only_annotations;
pub use tool_failure::tool_failure;

#[cfg(test)]
mod error_result_tests;
#[cfg(test)]
mod project_path_property_tests;
#[cfg(test)]
mod read_only_annotations_tests;
#[cfg(test)]
mod tool_failure_tests;
