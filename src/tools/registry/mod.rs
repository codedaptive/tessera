//! The tools as the server serves them: `tool_registry` builds the `ToolRegistry` the CLI's `serve` hands the
//! server. Project-backed tools share `ProjectTool::call_with_answer`; explore adds trusted listing text and
//! per-session emission history after that shared project admission.

mod explore_tool;
mod explore_tool_call;
#[cfg(test)]
mod explore_tool_call_tests;
mod handle_explore_in_session;
#[cfg(test)]
mod handle_explore_in_session_tests;
mod not_indexed_text;
mod project_answer;
mod project_tool;
mod project_tool_call;
mod project_tool_call_with_answer;
#[cfg(test)]
mod project_tool_call_with_answer_tests;
mod refuse_path_argument;
mod refuse_sensitive_path;
mod tool_registry;

pub use not_indexed_text::not_indexed_text;
pub use project_answer::ProjectAnswer;
pub use project_tool::ProjectTool;
pub use refuse_path_argument::refuse_path_argument;
pub(crate) use refuse_sensitive_path::refuse_sensitive_path;
pub use tool_registry::tool_registry;

#[cfg(test)]
mod index_root_fixture_tests;
#[cfg(test)]
mod not_indexed_text_tests;
#[cfg(test)]
mod project_tool_call_tests;
#[cfg(test)]
mod refuse_path_argument_tests;
#[cfg(test)]
mod refuse_sensitive_path_tests;
#[cfg(test)]
mod tool_registry_tests;
