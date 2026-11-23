//! Injectable dispatch for CLI navigation over an indexed project.

use super::super::graph::{graph_command, graph_options};
use super::super::query::{query_command, QUERY_OPTIONS};
use super::super::support::{nav_command_help, nav_error, open_nav_project, parse_nav_args};
use super::{files_command, node_args, node_offset, node_symbols_command};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
use ::tool_node::handlers::node::handle_node_js_offset;
use ::tool_support::folder::{is_partial_folder, PARTIAL_INDEX_SIGN};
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

/// Answers supported navigation commands; an unhandled command leaves both streams untouched. A successful `node`
/// answer from a partial folder is followed by `PARTIAL_INDEX_SIGN`: on stderr for `--json`, after a blank line on
/// stdout for text.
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
        "node" if json => node_symbols_command(&project, json_file.unwrap_or_default(), out)
            .and_then(|status| sign_partial(status, &root, "", err)),
        "node" => {
            let answer =
                handle_node_js_offset(&project, &handler_args, node_offset(&options), None);
            writeln!(
                out,
                "{}",
                answer.content.first().map_or("", |item| item.text.as_str())
            )
            .map(|()| i32::from(answer.is_error))
            .map_err(|error| error.to_string())
            .and_then(|status| sign_partial(status, &root, "\n", out))
        }
        "files" => files_command(&project, &options, glyphs, out, err),
        "query" => query_command(&project, &options, glyphs, out, err),
        _ => graph_command(command, &project, &root, &options, glyphs, out),
    };
    Some(
        match result.and_then(|status| project.close().map(|()| status)) {
            Ok(status) => status,
            Err(error) => nav_error(glyphs, err, &format!("{failure}: {error}")),
        },
    )
}

/// Writes `PARTIAL_INDEX_SIGN` after `separator` as one line on `stream` when `status` is 0 and `root` is a partial
/// folder; returns `status`.
fn sign_partial(
    status: i32,
    root: &Path,
    separator: &str,
    stream: &mut dyn Write,
) -> Result<i32, String> {
    if status == 0 && is_partial_folder(root) {
        writeln!(stream, "{separator}{PARTIAL_INDEX_SIGN}").map_err(|error| error.to_string())?;
    }
    Ok(status)
}
