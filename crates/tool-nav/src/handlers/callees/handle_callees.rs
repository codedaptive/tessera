//! `handle_callees`: answer `codegraph_callees`.

use serde_json::{Map, Value};

use crate::server::protocol::ToolResult;
use crate::sync::WorktreeIndexMismatch;
use crate::tools::handlers::symbols::{neighbour_answer, NeighbourSide};
use crate::tools::project::IndexedProject;

/// The fork's `handleCallees`: the callees of the definitions `symbol` names, through `neighbour_answer`. The
/// worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_callees(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    neighbour_answer(project, args, NeighbourSide::Callees)
}
