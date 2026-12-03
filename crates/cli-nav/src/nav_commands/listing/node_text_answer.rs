//! `node` without `--json`: the codegraph_node answer, asked of the machine server (server spec rule 39).
//! Owed no ZUT (rule 11: every path past the arguments needs a real server); the ZITs in
//! crates/tessera/tests/cli/routed_tool_commands.rs and partial_answer_sign.rs run it through the built binary.

use super::super::support::{nav_error, not_initialized_text, warn_rebuild_in_progress, NavArgs};
use super::{node_args, node_offset, node_wire_offset};
use ::cli_support::{ask_server_tool, write_partial_index_sign, ControlFailure, Glyphs};
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

/// Prints `warn_rebuild_in_progress`'s warning on stderr while another process rebuilds the index, then sends
/// `codegraph_node` with `node_args`, `projectPath` (`root`, also the launch dir and index root) and the
/// `--offset` number as `node_wire_offset` sends it, through `ask_server_tool`; prints the answer's first text (for
/// a +Infinity offset, its past-the-end sentence saying `offset Infinity`) and a newline, then, when the answer
/// is not an error and carries the server's sign item (a partial folder's), `PARTIAL_INDEX_SIGN` after a blank line.
/// Returns 1 for a tool error, or after `Node lookup failed: <why>` on stderr when the server cannot be named,
/// reached or asked, cannot open the index, or a write (the warning's included) fails, or after the
/// CodeGraph-isn't-available text when the server finds no initialized index at `root`; else 0.
pub(crate) fn node_text_answer(
    options: &NavArgs,
    root: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if let Err(error) = warn_rebuild_in_progress(root, glyphs, err) {
        return nav_error(glyphs, err, &format!("Node lookup failed: {error}"));
    }
    let mut arguments = node_args(options);
    arguments.insert("projectPath".to_string(), Value::String(root.to_string_lossy().into_owned()));
    // JSON has no Infinity: node_wire_offset sends a finite stand-in and names the past-the-end text to put back.
    let (offset, restore) = node_wire_offset(node_offset(options));
    if let Some(offset) = offset {
        arguments.insert("offset".to_string(), offset);
    }
    let reply = match ask_server_tool(&|name| std::env::var(name).ok(), "codegraph_node", arguments, root, root, err) {
        Ok(reply) => reply,
        Err(ControlFailure::NotInitialized) => return nav_error(glyphs, err, &not_initialized_text("node", root)),
        Err(ControlFailure::Failed(why)) => return nav_error(glyphs, err, &format!("Node lookup failed: {why}")),
    };
    let first = reply.content.first().map_or("", |item| item.text.as_str());
    let text = match &restore {
        Some((from, to)) => format!("{}\n", first.replacen(from.as_str(), to, 1)),
        None => format!("{first}\n"),
    };
    let signed = !reply.is_error && reply.content.iter().skip(1).any(|item| item.text == PARTIAL_INDEX_SIGN);
    let written = out.write_all(text.as_bytes()).and_then(|()| {
        if signed { write_partial_index_sign(&text, false, out, err) } else { Ok(()) }
    });
    match written {
        Ok(()) => i32::from(reply.is_error),
        Err(error) => nav_error(glyphs, err, &format!("Node lookup failed: {error}")),
    }
}
