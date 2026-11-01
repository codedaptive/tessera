//! The tools as the server serves them: `tool_registry` builds the `ToolRegistry` the CLI's `serve` hands the
//! server, each tool a `ProjectTool` that finds and opens the call's project and runs its handler
//! (`crate::tools::handlers`).

mod nearest_index_root;
mod not_indexed_text;
mod project_answer;
mod project_tool;
mod project_tool_call;
mod refuse_path_argument;
mod tool_registry;

pub use nearest_index_root::nearest_index_root;
pub use not_indexed_text::not_indexed_text;
pub use project_answer::ProjectAnswer;
pub use project_tool::ProjectTool;
pub use refuse_path_argument::refuse_path_argument;
pub use tool_registry::tool_registry;

#[cfg(test)]
mod nearest_index_root_tests;
#[cfg(test)]
mod not_indexed_text_tests;
#[cfg(test)]
mod project_tool_call_tests;
#[cfg(test)]
mod refuse_path_argument_tests;
#[cfg(test)]
mod tool_registry_tests;
