use super::run_suspects;
use ::repo_state::WorktreeIndexMismatch;
use ::resolve_base::store_context::StoreContext;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::tool_failure;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Port of extension.ts `suspectsTool.handle`: a refused argument is success-shaped guidance, never an error (the
/// fork's "errors teach abandonment"); only a failed store read is a tool failure. The project's facts are read
/// through a `StoreContext` over its store and root. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_suspects(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let store = project.graph().store();
    match run_suspects(store, &StoreContext::new(store, project.root()), args) {
        Ok(text) => ToolResult::text(text),
        Err(error) => tool_failure(&error.to_string()),
    }
}
