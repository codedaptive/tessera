//! Stable ProjectAnswer entry: without a trusted session listing, follow-ups name only explore.
use super::handle_explore_with_capabilities::handle_explore_with_capabilities;
use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};
use std::cell::RefCell;

pub fn handle_explore(
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    handle_explore_with_capabilities(project, args, mismatch, false, &RefCell::default())
}
