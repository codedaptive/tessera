//! `ProjectAnswer`: a tool handler's shape.

use serde_json::{Map, Value};

use crate::server::protocol::ToolResult;
use crate::sync::WorktreeIndexMismatch;
use crate::tools::project::IndexedProject;

/// A handler: the answer to one call from the open project, the call's arguments, and the worktree mismatch when the
/// index belongs to another git working tree (`handle_status` prints it; most handlers leave it to `ProjectTool`).
pub type ProjectAnswer =
    fn(&IndexedProject, &Map<String, Value>, Option<&WorktreeIndexMismatch>) -> ToolResult;
