//! `handle_search`: answer `codegraph_search`.

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::handlers::clamped_number;
use ::tool_support::handlers::required_string;
use ::tool_support::handlers::tool_failure;
use ::tool_support::project::IndexedProject;
use ::tool_support::text::truncate_output;

use super::format_search_results::format_search_results;
use super::scoped_search_hits;
use ::tool_support::handlers::focus::focus_prefixes_of_call;
use ::tool_support::handlers::focus::nothing_in_focus_text;

/// The fork's `handleSearch`: `query` is required; `limit` defaults to 10, held to 1..=100. Fractions survive
/// focus overfetch; integer slicing follows. `kind` and focus filter hits; `scope: "repo"` lifts focus. An
/// outside-only set explains how to widen; globally absent hits use the plain not-found sentence. Read failures
/// are tool failures. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_search(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let query = match required_string(args, "query") {
        Ok(query) => query,
        Err(refused) => return refused,
    };
    let limit = clamped_number(args, "limit", 10.0, 1.0, 100.0);
    let kind = args.get("kind").and_then(Value::as_str);
    let prefixes = focus_prefixes_of_call(project, args, true);
    let (hits, found) = match scoped_search_hits(project, query, kind, limit, prefixes.as_deref()) {
        Ok(hits) => hits,
        Err(err) => return tool_failure(&err),
    };
    if let Some(err) = project.graph().take_error() {
        return tool_failure(&err.to_string());
    }
    if hits.is_empty() {
        if let (true, Some(prefixes)) = (found, prefixes.as_deref()) {
            return ToolResult::text(nothing_in_focus_text(args, prefixes));
        }
        return ToolResult::text(format!("No results found for \"{query}\""));
    }
    ToolResult::text(truncate_output(&format_search_results(&hits)))
}
