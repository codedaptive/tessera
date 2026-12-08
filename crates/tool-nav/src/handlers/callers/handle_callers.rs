//! `handle_callers`: answer `codegraph_callers`.

use serde_json::{Map, Value};

use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::answer_json_judged_in_one_state;
use ::tool_support::handlers::clamped_number;
use ::tool_support::handlers::required_string;
use ::tool_support::handlers::symbols::neighbour_answer;
use ::tool_support::handlers::symbols::NeighbourSide;
use ::tool_support::project::IndexedProject;

use super::callers_json_answer::callers_json_answer;
use crate::handlers::impact::read_impact_args;

/// The fork's `handleCallers`. A missing or empty `symbol` is refused before any read, with no `Index:` line; then a
/// `format` other than absent, null, `text` or `json` is answered with `read_impact_args`' guidance, as plain text.
/// `json` clamps `limit` to 1..100 (default 20) here, the MCP tool's bound, and passes it to `callers_json_answer`,
/// read in one state of the index (`answer_json_judged_in_one_state`): the CLI's callers object with its
/// `completeness`, `indexState` and `staleFiles` (SPEC-codegraph-server rules 45, 46 and 53), or the catch-up guidance
/// object with its `not-run` completeness when an index layer is not caught up over its base's new revision (rule 11).
/// Otherwise, as text, the fork's callers listing through `neighbour_answer`. The worktree notice is the caller's
/// (`_mismatch` is unread).
pub fn handle_callers(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
    match read_impact_args(args) {
        Err(guidance) => ToolResult::text(guidance),
        Ok(true) => {
            let limit = clamped_number(args, "limit", 20.0, 1.0, 100.0);
            answer_json_judged_in_one_state(project, |p| callers_json_answer(p, args, symbol, limit))
        }
        Ok(false) => neighbour_answer(project, args, NeighbourSide::Callers),
    }
}
