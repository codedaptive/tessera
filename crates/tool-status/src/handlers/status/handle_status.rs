//! `handle_status`: answer `codegraph_status`.

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::project::IndexedProject;

use super::handle_status_result::handle_status_result;
use super::read_status_facts::read_status_facts;

/// The status of `project` (`read_status_facts`, `render_status`), with the verbose worktree warning when the index
/// belongs to another working tree (`mismatch`). The tool takes no arguments but `projectPath`, so `_args` is
/// unread. A failed store read is the fork's tool failure.
pub fn handle_status(
    project: &IndexedProject,
    _args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    handle_status_result(read_status_facts(project), mismatch)
}
