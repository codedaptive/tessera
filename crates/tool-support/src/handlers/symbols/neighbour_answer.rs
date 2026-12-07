//! `neighbour_answer`: the answer of `codegraph_callers` and `codegraph_callees`.

use super::neighbour_parts::neighbour_parts;
use super::neighbour_side::NeighbourSide;
use ::server_core::protocol::ToolResult;
use crate::handlers::answer_in_one_state;
use crate::handlers::required_string;
use crate::project::IndexedProject;
use serde_json::{Map, Value};

/// The fork's callers/callees answers (src/mcp/tools.ts, 4fdda779). A missing or empty `symbol` is refused before
/// any read, with no `Index:` line. Otherwise `neighbour_parts` reads the answer in one state of the index
/// (`answer_in_one_state`; SPEC-codegraph-server rules 53 and 54). A callers answer ends with a blank line and its
/// completeness line (`callers_completeness` for a found symbol, `not_found_completeness` for a symbol not found,
/// with `incomplete-index` and `stale` added for the state read and the used files that differ on disk, and
/// `cut-short` when the cap cut the listing); callees
/// have no completeness line and end with a blank line. Then come a `Stale:` line for each used file that differs on
/// disk, and last the `Index:` lines. The notes and that end follow the cut, whole: the listing before them is cut
/// at the fork's cap (`truncate_output`). A read that failed is the call's failure, with no `Index:` line.
pub fn neighbour_answer(
    project: &IndexedProject,
    args: &Map<String, Value>,
    side: NeighbourSide,
) -> ToolResult {
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
    answer_in_one_state(project, |p| neighbour_parts(p, args, side, symbol))
}
