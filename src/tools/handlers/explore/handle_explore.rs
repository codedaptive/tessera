//! Stable ProjectAnswer entry: without a trusted session listing, follow-ups name only explore.
use crate::server::protocol::ToolResult;
use crate::sync::WorktreeIndexMismatch;
use crate::tools::project::IndexedProject;
use serde_json::{Map, Value};
use super::handle_explore_with_capabilities::handle_explore_with_capabilities;

pub fn handle_explore(
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    handle_explore_with_capabilities(project, args, mismatch, false)
}
