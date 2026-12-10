//! `node_answer`: a `node` answer, caught up once when it used a stale file or, for an answer that shows
//! source, when the folder's revision moved.

use std::cell::RefCell;

use serde_json::{Map, Value};

use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::handlers::{
    answer_in_one_state_caught_up, one_state_text_with_folder, read_moved_caught_up, required_string, OneStateAnswer,
};
use ::tool_support::project::IndexedProject;
use ::tool_support::tokens_saved::noting_files;

use super::file_view_parts::file_view_parts;
use super::js_whole_number::js_whole_number;
use super::node_parts::node_parts;
use super::read_node_args::read_node_args;

/// The fork's `handleNode`, with `offset` (a JavaScript number) kept only above 0 and floored (`js_whole_number`;
/// `Infinity` stays). A `file` with no `symbol` is the file mode (`file_view_parts`). Otherwise `symbol` is required
/// (as given, untrimmed): a missing or empty one is refused before any read, with no `Index:` line. Either mode is
/// read in one state of the index (SPEC-codegraph-server rules 53-55): when that read used a file that differs on
/// disk and `fresh_sync` is lent, the root is caught up once and the answer is a single re-read, whose own `Stale:`
/// lines list a file the catch-up did not bring level (`answer_in_one_state_caught_up`). An answer that shows source
/// (the file mode without `symbolsOnly`, the symbol mode with `includeCode`) is also caught up once when the folder's
/// checked-out revision moved from the one the index records (never while the index is copied in), and when the
/// re-read still shows it moved, its `Stale:` lines add the used files that differ since the recorded revision and a
/// `Folder: <revision>` line names the folder's own revision (`read_moved_caught_up`, `one_state_text_with_folder`).
/// The answer ends with a blank line, those `Stale:` lines, that `Folder:` line and the `Index:` lines. A store read
/// that failed, other than for a stale layer (`stale_layer_answer`'s guidance), is the fork's tool failure, with no
/// `Index:` line. The files the answered read used (the file shown, in the file mode) are noted into `files`
/// (`noting_files`), for the tokens-saved estimate.
pub(crate) fn node_answer(
    project: &IndexedProject,
    args: &Map<String, Value>,
    offset: Option<f64>,
    fresh_sync: Option<&dyn FreshSync>,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    let read = read_node_args(args);
    if read.symbol.is_empty() {
        if let Some(file) = read.file.as_deref() {
            let offset = js_whole_number(offset);
            return answer(
                project,
                fresh_sync,
                !read.symbols_only,
                noting_files(files, |p| file_view_parts(p, file, offset, read.limit, read.symbols_only)),
            );
        }
    }
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
    answer(project, fresh_sync, read.include_code, noting_files(files, |p| node_parts(p, &read, symbol)))
}

/// `read`'s answer: with `source`, as `read_moved_caught_up` reads it and `one_state_text_with_folder` gives it;
/// without, as `answer_in_one_state_caught_up` gives it.
fn answer(
    project: &IndexedProject,
    fresh_sync: Option<&dyn FreshSync>,
    source: bool,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    if !source {
        return answer_in_one_state_caught_up(project, fresh_sync, read);
    }
    match read_moved_caught_up(project, false, fresh_sync, read) {
        Ok((outcome, stale, moved)) => one_state_text_with_folder(outcome, &stale, moved.as_ref()),
        Err(failure) => failure,
    }
}
