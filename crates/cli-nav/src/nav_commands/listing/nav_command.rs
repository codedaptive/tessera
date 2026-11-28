//! Injectable dispatch for CLI navigation over an indexed project.

use super::super::graph::{graph_command, graph_options};
use super::super::query::{query_command, QUERY_OPTIONS};
use super::super::support::{
    nav_command_help, nav_error, open_nav_project, parse_nav_args, NavArgs,
};
use super::{files_command, node_args, node_offset, node_symbols_command};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::{write_partial_index_sign, Glyphs};
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
use ::tool_node::handlers::node::handle_node_js_offset;
use ::tool_support::folder::is_partial_folder;
use ::tool_support::project::IndexedProject;
use std::io::Write;
use std::path::Path;

const NODE_OPTIONS: &[&str] = &[
    "-p, --path <path>",
    "-f, --file <file>",
    "--offset <number>",
    "--limit <number>",
    "--symbols-only",
    "-j, --json",
];
const FILES_OPTIONS: &[&str] = &[
    "-p, --path <path>",
    "--filter <dir>",
    "--pattern <glob>",
    "--format <format>",
    "--max-depth <number>",
    "--no-metadata",
    "-j, --json",
];

/// Answers supported navigation commands; an unhandled command leaves both streams untouched. An exit-0 answer of
/// `node`, `query`, `callers`, `callees` or `impact` from a partial folder, a not-found answer included, is followed by
/// `PARTIAL_INDEX_SIGN` through `write_partial_index_sign`: on stderr for `--json`, after a blank line on stdout for
/// text. `files` signs its own answers.
pub fn nav_command(
    command: &str,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Option<i32> {
    let (declarations, positional_limit, failure) = match command {
        "node" => (NODE_OPTIONS, 1, "Node lookup failed"),
        "files" => (FILES_OPTIONS, 0, "Failed to list files"),
        "query" => (QUERY_OPTIONS, 1, "Search failed"),
        "callers" => (graph_options(command), 1, "callers failed"),
        "callees" => (graph_options(command), 1, "callees failed"),
        "impact" => (graph_options(command), 1, "impact failed"),
        _ => return None,
    };
    let options = match parse_nav_args(command, args, declarations, positional_limit) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return Some(1);
        }
    };
    if options.options.contains_key("--help") {
        return Some(match write!(out, "{}", nav_command_help(command)) {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("{failure}: {error}")),
        });
    }
    if command == "query" && options.positionals.is_empty() {
        let _ = writeln!(err, "error: missing required argument 'search'");
        return Some(1);
    }
    let handler_args = node_args(&options);
    if command == "node"
        && !handler_args.contains_key("file")
        && !handler_args.contains_key("symbol")
    {
        return Some(nav_error(glyphs, err, &format!(
            "Pass a symbol name (e.g. '{PROGRAM_NAME} node parseToken') or a file (e.g. '{PROGRAM_NAME} node -f src/auth.ts', or '{PROGRAM_NAME} node src/auth.ts')."
        )));
    }
    let json = command == "node" && options.options.contains_key("--json");
    let json_file = handler_args.get("file").and_then(|file| file.as_str());
    if json
        && (json_file.is_none()
            || handler_args.contains_key("symbol")
            || !options.options.contains_key("--symbols-only"))
    {
        return Some(nav_error(
            glyphs,
            err,
            "--json lists a file's symbols: pass --file <path> with --symbols-only.",
        ));
    }
    let root = resolve_project_path(options.options.get("--path").map(String::as_str), cwd);
    if !is_initialized(&root) {
        let path = root.display();
        let message = match command {
            "node" => format!("CodeGraph isn't available here — no .codegraph/ index exists in {path}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable CodeGraph with '{PROGRAM_NAME} init'.)"),
            _ => format!("CodeGraph not initialized in {path}"),
        };
        return Some(nav_error(glyphs, err, &message));
    }
    let project = match open_nav_project(&root, glyphs, err) {
        Ok(project) => project,
        Err(error) => return Some(nav_error(glyphs, err, &format!("{failure}: {error}"))),
    };
    let result = match command {
        "files" => files_command(&project, &options, glyphs, out, err)
            .and_then(|status| project.close().map(|()| status)),
        _ => signed_answer(command, project, &root, &options, glyphs, out, err),
    };
    Some(match result {
        Ok(status) => status,
        Err(error) => nav_error(glyphs, err, &format!("{failure}: {error}")),
    })
}

/// Renders the answer of `node`, `query` or a graph command, writes it to `out` as rendered (failures included) and
/// closes `project` unless rendering or writing failed. Only after a clean close with status 0 does a partial
/// folder's sign follow, so an exit-1 answer never carries it.
fn signed_answer(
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
