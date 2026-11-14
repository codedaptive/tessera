//! `context <task...>`: relevant symbols, relationships and code blocks for a task, as markdown or JSON
//! (`codegraph.ts:1630-1677` at `4fdda779`).

use super::build_context_text::build_context_text;
use crate::nav_commands::support::{js_parse_int, nav_error, open_nav_project, parse_nav_args};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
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
/// failure to open, build, print or close.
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
    let format = options.options.get("--format").map_or("markdown", String::as_str);
    if format != "markdown" && format != "json" {
        return nav_error(glyphs, err, &format!("Unknown format \"{format}\" — use \"markdown\" or \"json\"."));
    }
    let max_nodes = match options.options.get("--max-nodes") {
        None => None,
        Some(text) => match js_parse_int(text) {
            // NaN fails `>= 1.0` too. The cast saturates, as a huge JavaScript limit never binds.
            parsed if parsed >= 1.0 => Some(parsed as usize),
            _ => {
                return nav_error(glyphs, err, &format!("--max-nodes expects a positive integer, got \"{text}\"."));
            }
        },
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
    let printed = build_context_text(&project, &task, max_nodes, include_code, format == "json")
        .and_then(|text| writeln!(out, "{text}").map_err(|error| error.to_string()));
    match printed.and_then(|()| project.close()) {
        Ok(()) => 0,
        Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    }
}
