//! `node_answer`: a `codegraph_node` answer, caught up once when it used a stale file.

use serde_json::{Map, Value};

use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::handlers::answer_in_one_state_caught_up;
use ::tool_support::handlers::required_string;
use ::tool_support::project::IndexedProject;

use super::file_view_parts::file_view_parts;
use super::js_whole_number::js_whole_number;
use super::node_parts::node_parts;
use super::read_node_args::read_node_args;

/// The fork's `handleNode`, with `offset` (a JavaScript number) kept only above 0 and floored (`js_whole_number`;
/// `Infinity` stays). A `file` with no `symbol` is the file mode (`file_view_parts`). Otherwise `symbol` is required
/// (as given, untrimmed): a missing or empty one is refused before any read, with no `Index:` line. Either mode is
/// read in one state of the index (`answer_in_one_state_caught_up`; SPEC-codegraph-server rules 53-55): when that
/// read used a file that differs on disk and `fresh_sync` is lent, the root is caught up once and the answer is a
/// single re-read, whose own `Stale:` lines list a file the catch-up did not bring level. The answer ends with a
/// blank line, those `Stale:` lines and the `Index:` lines. A store read that failed, other than for a stale layer
/// (`stale_layer_answer`'s guidance), is the fork's tool failure, with no `Index:` line.
pub(crate) fn node_answer(
    project: &IndexedProject,
    args: &Map<String, Value>,
    offset: Option<f64>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let read = read_node_args(args);
    if read.symbol.is_empty() {
        if let Some(file) = read.file.as_deref() {
            let offset = js_whole_number(offset);
            return answer_in_one_state_caught_up(project, fresh_sync, |p| {
                file_view_parts(p, file, offset, read.limit, read.symbols_only)
            });
        }
    }
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
    answer_in_one_state_caught_up(project, fresh_sync, |p| node_parts(p, &read, symbol))
}
