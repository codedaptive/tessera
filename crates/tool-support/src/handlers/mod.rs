//! Shared tool handler helpers: read-only annotations, the `projectPath` property, error answers, the open-failure
//! guidance, and argument readers, alongside focus, node, symbol and Xiu answer helpers. `crate::registry` adapts
//! handlers to the server's `Tool`.

pub mod focus;
pub mod node;
pub mod symbols;
pub mod xiu;
pub mod clamped_number;
pub mod error_result;
pub mod js_number;
pub mod open_failure_guidance;
pub mod project_path_property;
pub mod read_only_annotations;
pub mod required_string;
pub mod tool_failure;
pub use clamped_number::clamped_number;
pub use error_result::error_result;
pub use js_number::js_number;
pub use open_failure_guidance::OPEN_FAILURE_GUIDANCE;
pub use project_path_property::project_path_property;
pub use read_only_annotations::read_only_annotations;
pub use required_string::required_string;
pub use tool_failure::tool_failure;
#[cfg(any(test, feature = "test-support"))]
pub mod test_graph;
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
