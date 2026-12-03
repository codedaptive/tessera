//! `handle_grep`: answer `codegraph_grep`.

use super::grep_parts::grep_parts;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::{answer_in_one_state, answer_json_in_one_state};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Port of grep-mcp.ts `handleGrepTool`. A missing `pattern` and a `strict` that is not a boolean are refused before
/// any read, success-shaped, with no index state. Otherwise the answer is `grep_parts` read in one state of the index
/// (SPEC-codegraph-server rules 53 and 54). As text (`answer_in_one_state`): the hits or the guidance, then a blank
/// line, a `Stale: <path>` line for each file with shown hits that differs on disk and the `Index:` lines of the state
/// read; the hits are cut shorter to leave that end room. With `json: true` (`answer_json_in_one_state`): the hits
/// object, never cut, also carries `indexState`, and `staleFiles` when a file with shown hits is stale; guidance with
/// no hits object is answered as text. A refused pattern and a failed search carry no index state.
pub fn handle_grep(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let Some(pattern) = args.get("pattern").and_then(Value::as_str) else {
        return ToolResult::text(
            "codegraph_grep needs a `pattern` string (a regex, or a literal with fixed: true).",
        );
    };
    if args
        .get("strict")
        .is_some_and(|value| !value.is_null() && !value.is_boolean())
    {
        return ToolResult::text("strict must be true or false.");
    }
    if args.get("json").and_then(Value::as_bool) == Some(true) {
        return answer_json_in_one_state(project, |p| grep_parts(p, args, pattern));
    }
    answer_in_one_state(project, |p| grep_parts(p, args, pattern))
}
