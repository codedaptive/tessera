//! Serialize one session's view, build and completed emission after project admission.
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use crate::explore::session::view_for_project;
use crate::explore::session::ExploreSessionState;
use crate::handlers::explore::build_explore_with_capabilities;
use crate::handlers::explore::handle_explore_with_capabilities;
use ::tool_support::handlers::required_string;
use ::tool_support::handlers::tool_failure;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

pub(super) fn handle_explore_in_session(
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    session: &SessionCall<'_>,
    node_listed: bool,
) -> ToolResult {
    // Rust's opaque slot can be poisoned or owned by another tool. Bookkeeping must not fail an
    // answer: release either guard and run untracked, preserving the unknown value and poison.
    // This fallback is a Rust slot policy, not a mutex behaviour inherited from TypeScript.
    let mut held = match session.session_state.lock() {
        Ok(held) => held,
        Err(poisoned) => {
            drop(poisoned);
            return handle_explore_with_capabilities(project, args, mismatch, node_listed);
        }
    };
    let Some(state) = held
        .get_or_insert_with(|| Box::new(ExploreSessionState::default()))
        .downcast_mut::<ExploreSessionState>()
    else {
        drop(held);
        return handle_explore_with_capabilities(project, args, mismatch, node_listed);
    };
    // Keep the lock through recording so another call cannot build against the same old view.
    // Only the resolved project's answer is built here; dispatch and admission stay outside the lock.
    let view = state.view();
    let prior = view_for_project(Some(&view), &project.root().to_string_lossy());
    let query = match required_string(args, "query") {
        Ok(query) => query,
        Err(result) => return result,
    };
    match build_explore_with_capabilities(project, query, args, prior.as_ref(), node_listed) {
        Ok(answer) => {
            state.record(answer.emission);
            ToolResult::text(answer.text)
        }
        Err(message) => tool_failure(&message),
    }
}
