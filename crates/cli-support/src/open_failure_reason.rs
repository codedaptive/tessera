//! The reason in a server answer that says the index exists but could not be opened.

use ::server_core::protocol::ToolResult;

/// The line the server appends to an index it cannot open (`call.projects.open` failing in
/// crates/tool-support/src/registry/project_tool_answer_call.rs). It is MCP guidance for an agent, not command
/// text: a command drops it and prints only the reason, in its own words, then exits 1.
const RETRY_GUIDANCE: &str = "\nRetry the call once; if it persists, continue without codegraph for this task and pass the message above on to the user.";

/// The text before the retry guidance when `result` is an error whose first text ends with it: the server's
/// reason, its `Error: ` line included; None for any other answer, which the command prints as it is.
pub(crate) fn open_failure_reason(result: &ToolResult) -> Option<String> {
    if !result.is_error {
        return None;
    }
    result
        .content
        .first()?
        .text
        .strip_suffix(RETRY_GUIDANCE)
        .map(str::to_string)
}
