//! Injectable dispatch for CLI navigation over an indexed project.

use super::super::graph::graph_options;
use super::super::query::QUERY_OPTIONS;
use super::super::signed_answer;
use super::super::support::{nav_command_help, nav_error, open_nav_project, parse_nav_args};
use super::{files_command, node_args, node_text_answer};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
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

/// Answers supported navigation commands; an unhandled command leaves both streams untouched. `node` without
/// `--json` asks the machine server (`node_text_answer`); the others open the index. An exit-0 answer of `node`,
/// `query`, `callers`, `callees` or `impact` from a partial folder, a not-found answer included, is followed by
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
    if command == "node" && !json {
        return Some(node_text_answer(&options, &root, glyphs, out, err));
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
