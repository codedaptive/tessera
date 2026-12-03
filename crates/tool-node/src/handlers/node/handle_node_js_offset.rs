//! `handle_node_js_offset`: answer `codegraph_node` with the offset given as a JavaScript number.

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::handlers::answer_in_one_state;
use ::tool_support::handlers::required_string;
use ::tool_support::project::IndexedProject;

use super::handle_file_view::handle_file_view;
use super::js_whole_number::js_whole_number;
use super::node_parts::node_parts;
use super::read_node_args::read_node_args;

/// The fork's `handleNode`, with `offset` (a JavaScript number, such as the CLI's `parseInt` of `--offset`) read
/// in place of `args["offset"]`, kept only above 0 and floored (`js_whole_number`; `Infinity` stays). A `file` with
/// no `symbol` is the file mode (`handle_file_view`). Otherwise `symbol` is required (as given, untrimmed): a
/// missing or empty one is refused before any read, with no `Index:` line. The symbol answer (`node_parts`) is read
/// in one state of the index (`answer_in_one_state`; SPEC-codegraph-server rules 53-55): it ends with a blank line,
/// a `Stale:` line for each stale file among the definitions' files, and the `Index:` lines. A store read that failed
/// is the fork's tool failure, with no `Index:` line. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_node_js_offset(
    project: &IndexedProject,
    args: &Map<String, Value>,
    offset: Option<f64>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let read = read_node_args(args);
    if read.symbol.is_empty() {
        if let Some(file) = read.file.as_deref() {
            let offset = js_whole_number(offset);
            return handle_file_view(project, file, offset, read.limit, read.symbols_only);
        }
    }
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
    answer_in_one_state(project, |p| node_parts(p, &read, symbol))
}
