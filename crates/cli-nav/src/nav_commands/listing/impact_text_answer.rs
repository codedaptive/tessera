//! `impact` without `--json`: the codegraph_impact answer, asked of the machine server (server spec rule 39, first
//! bullet), so its entry marks come with it (rule 49).
//! Owed no ZUT (rule 11: every path past the arguments needs a real server); the ZITs in
//! crates/tessera/tests/cli/nav_through_server.rs and partial_answer_sign.rs run it through the built binary.

use super::super::graph::impact_depth;
use super::super::support::{nav_error, not_initialized_text, warn_rebuild_in_progress, NavArgs};
use ::cli_support::{ask_server_tool, write_partial_index_sign, ControlFailure, Glyphs};
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::Path;

const FAILURE: &str = "impact failed";

/// Prints `warn_rebuild_in_progress`'s warning on stderr while another process rebuilds the index, then sends
/// `codegraph_impact` with the symbol, `--file` when given, `--depth` as `impact_depth` reads it when it is a number
/// (else the tool's default) and `projectPath` (`root`, also the launch dir and index root) through
/// `ask_server_tool`. Prints the answer's first text and a newline, then, when the answer is not an error and carries
/// the server's sign item (a partial folder's), `PARTIAL_INDEX_SIGN` after a blank line. Returns 1 for a tool error,
/// or after `impact failed: <why>` on stderr when the server cannot be named, reached or asked, cannot open the
/// index, or a write fails, or after the not-initialized line naming `start` when the server finds no initialized
/// index at `root`; else 0.
pub(crate) fn impact_text_answer(
    options: &NavArgs,
    start: &Path,
    root: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if let Err(error) = warn_rebuild_in_progress(root, glyphs, err) {
        return nav_error(glyphs, err, &format!("{FAILURE}: {error}"));
    }
    let mut arguments = Map::new();
    arguments.insert("symbol".into(), json!(options.positionals[0]));
    if let Some(file) = options.options.get("--file") {
        arguments.insert("file".into(), json!(file));
    }
    if let Some(depth) = options.options.get("--depth") {
        let depth = impact_depth(Some(depth));
        if !depth.is_nan() {
            arguments.insert("depth".into(), json!(depth));
        }
    }
    arguments.insert("projectPath".into(), Value::String(root.to_string_lossy().into_owned()));
    let reply = match ask_server_tool(&|name| std::env::var(name).ok(), "codegraph_impact", arguments, root, root, err) {
        Ok(reply) => reply,
        Err(ControlFailure::NotInitialized) => return nav_error(glyphs, err, &not_initialized_text("impact", start)),
        Err(ControlFailure::Failed(why)) => return nav_error(glyphs, err, &format!("{FAILURE}: {why}")),
    };
    let text = format!("{}\n", reply.content.first().map_or("", |item| item.text.as_str()));
    let signed = !reply.is_error && reply.content.iter().skip(1).any(|item| item.text == PARTIAL_INDEX_SIGN);
    let written = out.write_all(text.as_bytes()).and_then(|()| {
        if signed { write_partial_index_sign(&text, false, out, err) } else { Ok(()) }
    });
    match written {
        Ok(()) => i32::from(reply.is_error),
        Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    }
}
