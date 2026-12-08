//! `handle_search`: answer `codegraph_search`.

use serde_json::{Map, Value};

use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::answer_in_one_state;
use ::tool_support::handlers::required_string;
use ::tool_support::project::IndexedProject;

use super::search_parts::search_parts;

/// The fork's `handleSearch`: a missing or empty `query` is refused before any read, with no `Index:` line.
/// Otherwise `search_parts` reads the answer in one state of the index (`answer_in_one_state`;
/// SPEC-codegraph-server rules 53 and 54): the hits or the not-found sentence, then a blank line, a `Stale: <path>`
/// line for each shown hit's file that differs on disk and the `Index:` lines of the state read. The hits are cut
/// at the fork's cap (`truncate_output`) and that end follows the cut. A read failure other than a stale layer
/// (`stale_layer_answer`'s guidance) is the tool failure, with no `Index:` line. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_search(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let query = match required_string(args, "query") {
        Ok(query) => query,
        Err(refused) => return refused,
    };
    answer_in_one_state(project, |p| search_parts(p, args, query))
}
