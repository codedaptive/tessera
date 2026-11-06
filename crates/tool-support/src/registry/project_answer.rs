//! `ProjectAnswer`: a tool handler's shape.

use serde_json::{Map, Value};

use crate::server::protocol::ToolResult;
use crate::sync::WorktreeIndexMismatch;
use crate::tools::project::IndexedProject;

/// A handler: the answer from the open project, the call's arguments with trusted session focus injected by
/// `ProjectTool::call_with_answer`, and the worktree mismatch (`handle_status` prints it; most handlers leave it to `ProjectTool`).
pub type ProjectAnswer =
    fn(&IndexedProject, &Map<String, Value>, Option<&WorktreeIndexMismatch>) -> ToolResult;
