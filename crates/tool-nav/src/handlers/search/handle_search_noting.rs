//! `handle_search_noting`: answer `search`, noting the files its hits show.
//! No sibling test: it reads a real store. `handle_search_tests.rs` proves the answer through `handle_search`, and
//! `tokens_saved_baseline_search_caps_distinct_files_in_shown_order`
//! (crates/tessera/tests/tools/tool_tokens_saved_baseline.rs) proves the files it notes.

use std::cell::RefCell;

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::answer_in_one_state;
use ::tool_support::handlers::required_string;
use ::tool_support::project::IndexedProject;
use ::tool_support::tokens_saved::noting_files;

use super::search_parts::search_parts;

/// The fork's `handleSearch`: a missing or empty `query` is refused before any read, with no `Index:` line.
/// Otherwise `search_parts` reads the answer in one state of the index (`answer_in_one_state`;
/// SPEC-codegraph-server rules 53 and 54): the hits or the not-found sentence, then a blank line, a `Stale: <path>`
/// line for each shown hit's file that differs on disk and the `Index:` lines of the state read. The hits are cut
/// at the fork's cap (`truncate_output`) and that end follows the cut. A read failure other than a stale layer
/// (`stale_layer_answer`'s guidance) is the tool failure, with no `Index:` line.
///
/// `files` is replaced with the hits' distinct files in the order the answer lists them (`noting_files` over the
/// read's used files, which `search_parts` takes in hit order), for the tokens-saved baseline (rule 25); a refused
/// call and the catch-up guidance note none.
pub(crate) fn handle_search_noting(
    project: &IndexedProject,
    args: &Map<String, Value>,
    files: &RefCell<Vec<String>>,
) -> ToolResult {
    let query = match required_string(args, "query") {
        Ok(query) => query,
        Err(refused) => return refused,
    };
    answer_in_one_state(project, noting_files(files, |p| search_parts(p, args, query)))
}
