//! `handle_imports`: C2's answer for a caller with no fresh-sync handle.
//!
//! No sibling test: it only calls `answer_imports`, which the integration tests of
//! crates/tool-parse-check/tests/parse_check/xiu_imports.rs prove.

use super::answer_imports;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// `answer_imports` with no handle, the shape `ProjectTool` serves: a stale file is not caught up and answers stale.
pub fn handle_imports(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    answer_imports(project, args, None)
}
