//! `context <task...>`: relevant symbols, relationships and code blocks for a task, as markdown or JSON
//! (`codegraph.ts:1630-1677` at `4fdda779`).

use super::build_context_text::build_context_text;
use super::context_options::context_options;
use crate::nav_commands::support::{nav_error, open_nav_project, parse_nav_args};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::{write_partial_index_sign, Glyphs};
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
use ::tool_support::folder::is_partial_folder;
use std::io::Write;
use std::path::Path;

const CONTEXT_OPTIONS: &[&str] = &[
    "-p, --path <path>",
    "-f, --format <format>",
    "-n, --max-nodes <number>",
    "--no-code",
];

/// Commander's help after the usage line, in its 80-column layout: the format's default wraps under the
/// description column.
const CONTEXT_HELP: &str = "Build context for a task: relevant symbols, relationships, and code blocks\n\nOptions:\n\
    \x20 -p, --path <path>         Project path\n\
    \x20 -f, --format <format>     Output format: markdown or json (default:\n\
    \x20                           \"markdown\")\n\
    \x20 -n, --max-nodes <number>  Maximum number of symbols to include\n\
    \x20 --no-code                 Omit code blocks (structure only)\n\
    \x20 -h, --help                display help for command\n";

const FAILURE: &str = "Context build failed";

/// Parses `args`, prints the task's context on stdout and returns the exit status: 1 for a usage error, an
/// unknown format, a max-nodes value `parseInt` does not read as at least 1, an uninitialized project, or a
/// failure to open, build, print, close or write the sign. A printed and closed answer from a partial folder is
/// followed by `PARTIAL_INDEX_SIGN` through `write_partial_index_sign`: on stderr for `--format json`, after a blank
/// line on stdout for markdown.
pub fn context_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match parse_nav_args("context", args, CONTEXT_OPTIONS, usize::MAX) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if options.options.contains_key("--help") {
        return match write!(out, "Usage: {PROGRAM_NAME} context [options] <task...>\n\n{CONTEXT_HELP}") {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
        };
    }
    if options.positionals.is_empty() {
        let _ = writeln!(err, "error: missing required argument 'task'");
        return 1;
    }
    let (json, max_nodes) = match context_options(&options) {
        Ok(parsed) => parsed,
        Err(message) => return nav_error(glyphs, err, &message),
    };
    let root = resolve_project_path(options.options.get("--path").map(String::as_str), cwd);
    if !is_initialized(&root) {
        return nav_error(glyphs, err, &format!("CodeGraph not initialized in {}", root.display()));
    }
    let project = match open_nav_project(&root, glyphs, err) {
        Ok(project) => project,
        Err(error) => return nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    };
    let task = options.positionals.join(" ");
    let include_code = !options.options.contains_key("--no-code");
    let printed = build_context_text(&project, &task, max_nodes, include_code, json)
        .map(|text| format!("{text}\n"))
        .and_then(|answer| {
            out.write_all(answer.as_bytes())
                .map(|()| answer)
                .map_err(|error| error.to_string())
        });
    let signed = printed
        .and_then(|answer| project.close().map(|()| answer))
        .and_then(|answer| {
            if !is_partial_folder(&root) {
                return Ok(());
            }
            write_partial_index_sign(&answer, json, out, err).map_err(|error| error.to_string())
        });
    match signed {
        Ok(()) => 0,
        Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    }
}
