//! `handle_status_result`: the shared status success or failure projection.

use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::handlers::tool_failure::tool_failure;

use super::render_status::render_status;
use super::status_facts::StatusFacts;

/// Keep runtime status and injected measurements on the same rendering and store-error path.
pub(super) fn handle_status_result(
    facts: Result<StatusFacts, String>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    match facts {
        Ok(facts) => ToolResult::text(render_status(&facts, mismatch)),
        Err(err) => tool_failure(&err),
    }
}
