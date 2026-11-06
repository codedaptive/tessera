//! The tool handlers: each tool's answer as a plain function of the open project (`crate::tools::project`) and the
//! call's arguments, with its MCP definition. The registry (`crate::tools::registry`) serves them through the
//! server's `Tool`. The pieces every handler shares (the read-only annotations, the `projectPath` property, the
//! error answers, how a required text or a numeric argument is read) are here.

pub mod callees;
pub mod callers;
pub mod explore;
pub mod files;
pub(crate) mod focus;
pub mod grep;
pub mod impact;
pub mod node;
pub mod search;
pub mod status;
pub mod symbols;

mod clamped_number;
mod error_result;
mod js_number;
mod project_path_property;
mod read_only_annotations;
mod required_string;
mod tool_failure;

pub use clamped_number::clamped_number;
pub use error_result::error_result;
pub use js_number::js_number;
pub use project_path_property::project_path_property;
pub use read_only_annotations::read_only_annotations;
pub use required_string::required_string;
pub use tool_failure::tool_failure;

#[cfg(test)]
pub(crate) mod test_graph;

#[cfg(test)]
mod clamped_number_tests;
#[cfg(test)]
mod error_result_tests;
#[cfg(test)]
mod js_number_tests;
#[cfg(test)]
mod project_path_property_tests;
#[cfg(test)]
mod read_only_annotations_tests;
#[cfg(test)]
mod required_string_tests;
#[cfg(test)]
mod tool_failure_tests;
