//! An untracked explore answer using a trusted listing decision for follow-up text.
use super::build_explore_with_capabilities::build_explore_with_capabilities;
use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::handlers::required_string;
use ::tool_support::handlers::tool_failure;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

pub(crate) fn handle_explore_with_capabilities(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
    node_listed: bool,
) -> ToolResult {
    let query = match required_string(args, "query") {
        Ok(query) => query,
        Err(result) => return result,
    };
    match build_explore_with_capabilities(project, query, args, None, node_listed) {
        Ok(answer) => ToolResult::text(answer.text),
        Err(message) => tool_failure(&message),
    }
}
