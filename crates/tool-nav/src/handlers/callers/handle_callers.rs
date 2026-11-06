//! `handle_callers`: answer `codegraph_callers`.

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::handlers::symbols::neighbour_answer;
use ::tool_support::handlers::symbols::NeighbourSide;
use ::tool_support::project::IndexedProject;

/// The fork's `handleCallers`: the callers of the definitions `symbol` names, through `neighbour_answer`. The
/// worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_callers(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    neighbour_answer(project, args, NeighbourSide::Callers)
}
