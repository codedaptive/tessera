//! `handle_impact`: answer `codegraph_impact`.

use serde_json::{Map, Value};

use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::answer_in_one_state;
use ::tool_support::handlers::required_string;
use ::tool_support::project::IndexedProject;

use super::impact_json_answer::impact_json_answer;
use super::impact_parts::impact_parts;
use super::read_impact_args::read_impact_args;

/// The fork's `handleImpact`. A missing or empty `symbol` is refused before any read, with no `Index:` line; then a
/// `format` other than absent, null, `text` or `json` is answered with `read_impact_args`' guidance, as plain text.
/// `json` is `impact_json_answer` (SPEC-codegraph-server rules 45, 49 and 53). Otherwise, as text, `impact_parts`
/// reads the answer in one state of the index (`answer_in_one_state`; rules 53 and 54). The text answer ends with a
/// blank line, its completeness line (`impact_completeness` for a found symbol, `not_found_completeness` for a symbol
/// not found, with `incomplete-index` and `stale` added for the state read and the used files that differ on disk), a
/// `Stale:` line for each of those files, then the `Index:` lines. That end is kept whole: the reports before it are
/// cut shorter to leave it room. A read that failed is the call's failure, with no `Index:` line. The worktree notice
/// is the caller's (`_mismatch` is unread).
pub fn handle_impact(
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
        Ok(true) => impact_json_answer(project, args, symbol),
        Ok(false) => answer_in_one_state(project, |p| impact_parts(p, args, symbol)),
    }
}
