//! `tool_failure`: the answer to a call that failed inside a handler.

use ::server_core::protocol::ToolResult;

use super::error_result::error_result;

/// The fork's answer when a handler throws something it has no better text for (a store read that failed): an
/// error naming the failure and telling the agent to retry once, then go on without codegraph.
pub fn tool_failure(message: &str) -> ToolResult {
    error_result(&format!(
        "Tool execution failed: {message}. This is an internal codegraph error — retry the call once; if it \
         persists, continue without codegraph for this task."
    ))
}
