//! `handle_node_js_offset`: answer `codegraph_node` with the offset given as a JavaScript number.

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::handlers::symbols::find_symbol_matches;
use ::tool_support::handlers::required_string;
use ::tool_support::handlers::tool_failure;
use ::tool_support::project::IndexedProject;
use ::tool_support::text::truncate_output;

use super::handle_file_view::handle_file_view;
use super::js_whole_number::js_whole_number;
use super::narrow_matches::narrow_matches;
use super::read_node_args::read_node_args;
use super::render_definitions::render_definitions;
use super::render_node_section::render_node_section;

/// The fork's `handleNode`, with `offset` (a JavaScript number, such as the CLI's `parseInt` of `--offset`) read
/// in place of `args["offset"]`, kept only above 0 and floored (`js_whole_number`; `Infinity` stays). A `file` with
/// no `symbol` is the file mode (`handle_file_view`). Otherwise `symbol` is required (as given, untrimmed); its
/// definitions (`find_symbol_matches`), when several, narrow by `file` and `line` (`narrow_matches`). One definition
/// is its section (`render_node_section`); several are `render_definitions`. No definition is the fork's sentence,
/// with no did-you-mean (the fork's node lookup offers none). A store read that failed on the way is the fork's
/// tool failure. The worktree notice is the caller's (`_mismatch` is unread).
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
    let mut matches = find_symbol_matches(project, symbol);
    if let Some(err) = project.graph().take_error() {
        return tool_failure(&err.to_string());
    }
    if matches.is_empty() {
        return ToolResult::text(format!("Symbol \"{symbol}\" not found in the codebase"));
    }
    if matches.len() > 1 && (read.file.is_some() || read.line.is_some()) {
        matches = narrow_matches(matches, read.file.as_deref(), read.line);
    }
    let text = match matches.as_slice() {
        [one] => truncate_output(&render_node_section(project, one, read.include_code)),
        several => render_definitions(project, symbol, several, read.include_code),
    };
    if let Some(err) = project.graph().take_error() {
        return tool_failure(&err.to_string());
    }
    ToolResult::text(text)
}
