//! `codegraph_grep`: its definition, its answer, and the tool that serves it.

pub mod grep_definition;
mod grep_parts;
mod grep_tool;
mod grep_tool_call;
pub mod handle_grep;
mod pattern_refusal;
pub use grep_definition::grep_definition;
pub use grep_tool::GrepTool;
pub use handle_grep::handle_grep;
#[cfg(test)]
mod grep_definition_tests;
#[cfg(test)]
mod grep_tool_call_tests;
#[cfg(test)]
mod handle_grep_tests;
#[cfg(test)]
mod pattern_refusal_tests;
