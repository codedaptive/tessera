//! A navigation command's answer to a one-state read that never settled (SPEC-codegraph-server
//! rule 54).

use super::{print_graph_json, state_member_lines, state_members};
use ::store::LayerState;
use ::tool_support::completeness::unsettled_completeness;
use serde_json::Value;
use std::io::Write;

/// The answer with no rows, as the tools give it (`one_state_text`, `one_state_json`): the
/// `cut-short` completeness (`unsettled_completeness`) and the last `states` seen, as their end
/// lines (`state_member_lines`) or, under `json`, as an object of `completeness` and `indexState`;
/// status 0. A failed write is the command's failure.
pub(in crate::nav_commands) fn unsettled_answer(
    states: &[LayerState],
    json: bool,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let members = Value::Object(state_members(Some(&unsettled_completeness()), states, &[]));
    let written = if json {
        print_graph_json(&members, out)
    } else {
        out.write_all(state_member_lines(&members).as_bytes())
    };
    written.map(|()| 0).map_err(|error| error.to_string())
}
