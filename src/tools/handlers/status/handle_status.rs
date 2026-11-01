//! `handle_status`: answer `codegraph_status`.

use serde_json::{Map, Value};

use crate::server::protocol::ToolResult;
use crate::sync::WorktreeIndexMismatch;
use crate::tools::handlers::tool_failure::tool_failure;
use crate::tools::project::IndexedProject;

use super::read_status_facts::read_status_facts;
use super::render_status::render_status;

/// The status of `project` (`read_status_facts`, `render_status`), with the verbose worktree warning when the index
/// belongs to another working tree (`mismatch`). The tool takes no arguments but `projectPath`, so `_args` is
/// unread. A failed store read is the fork's tool failure.
pub fn handle_status(
    project: &IndexedProject,
    _args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    match read_status_facts(project) {
        Ok(facts) => ToolResult::text(render_status(&facts, mismatch)),
        Err(err) => tool_failure(&err),
    }
}
