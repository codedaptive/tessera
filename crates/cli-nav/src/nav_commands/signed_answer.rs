//! The answer of `node`, `query`, `implementations` or a graph command, followed by a partial folder's sign.
//! Owed no ZUT (rule 11: it needs a real index and git); the ZITs in
//! crates/tessera/tests/cli/partial_answer_sign.rs cover it.

use super::graph::graph_command;
use super::implementations::answer_implementations;
use super::listing::{node_args, node_offset, node_symbols_command};
use super::query::query_command;
use super::support::NavArgs;
use ::cli_support::{write_partial_index_sign, Glyphs};
use ::tool_node::handlers::node::handle_node_js_offset;
use ::tool_support::folder::is_partial_folder;
use ::tool_support::project::IndexedProject;
use std::io::Write;
use std::path::Path;

/// Renders the answer of `node`, `query`, `implementations` or a graph command, writes it to `out` as rendered
/// (failures included) and closes `project` unless rendering or writing failed. Only after a clean close with status
/// 0 does a partial folder's sign follow, so an exit-1 answer never carries it.
pub(in crate::nav_commands) fn signed_answer(
    command: &str,
    project: IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let json = options.options.contains_key("--json");
    let mut answer = Vec::new();
    let result = match command {
        "node" => node_answer(&project, options, json, &mut answer),
        "query" => query_command(&project, options, glyphs, &mut answer, err),
        "implementations" => answer_implementations(&project, root, options, glyphs, &mut answer),
        _ => graph_command(command, &project, root, options, glyphs, &mut answer),
    };
    let written = out.write_all(&answer).map_err(|error| error.to_string());
    let status = result.and_then(|status| written.map(|()| status))?;
    project.close()?;
    if status == 0 && is_partial_folder(root) {
        write_partial_index_sign(&String::from_utf8_lossy(&answer), json, out, err)
            .map_err(|error| error.to_string())?;
    }
    Ok(status)
}

/// Writes `node`'s answer: the file's symbol list for `--json`, else the handler's first text and a newline. The
/// status is 1 when the handler answered an error.
fn node_answer(
    project: &IndexedProject,
    options: &NavArgs,
    json: bool,
    answer: &mut dyn Write,
) -> Result<i32, String> {
    let handler_args = node_args(options);
    if json {
        let file = handler_args.get("file").and_then(|file| file.as_str());
        return node_symbols_command(project, file.unwrap_or_default(), answer);
    }
    let reply = handle_node_js_offset(project, &handler_args, node_offset(options), None);
    writeln!(
        answer,
        "{}",
        reply.content.first().map_or("", |item| item.text.as_str())
    )
    .map(|()| i32::from(reply.is_error))
    .map_err(|error| error.to_string())
}
