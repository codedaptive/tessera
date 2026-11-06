//! tool-grep's modules from the tools lane.

mod grep_definition;
mod grep_tool;
mod grep_tool_call;
pub mod handle_grep;
pub use grep_definition::grep_definition;
pub(crate) use grep_tool::GrepTool;
pub use handle_grep::handle_grep;
#[cfg(test)]
mod grep_definition_tests;
#[cfg(test)]
mod grep_tool_call_tests;
#[cfg(test)]
mod handle_grep_tests;
