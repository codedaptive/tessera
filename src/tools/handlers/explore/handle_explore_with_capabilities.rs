//! A trusted listing decision affects only follow-up text; production explore history remains untracked.
use super::build_explore_with_capabilities::build_explore_with_capabilities;
use crate::server::protocol::ToolResult;
use crate::sync::WorktreeIndexMismatch;
use crate::tools::{
    handlers::{required_string, tool_failure},
    project::IndexedProject,
};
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
