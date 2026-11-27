//! `explore <query...>`: the codegraph_explore answer on the command line
//! (`codegraph.ts:1585-1619` at `4fdda779`).

use super::explore_handler_args::explore_handler_args;
use crate::nav_commands::support::{nav_error, open_nav_project, parse_nav_args};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
use ::tool_explore::handlers::explore::handle_explore;
use ::tool_support::folder::{is_partial_folder, PARTIAL_INDEX_SIGN};
use std::io::Write;
use std::path::Path;

/// The fork's `--fresh` and `--checkpoint` are not declared, as for `query`: both are unknown options.
const EXPLORE_OPTIONS: &[&str] = &["-p, --path <path>", "--max-files <number>"];

/// Commander's help after the usage line, in its 80-column layout.
const EXPLORE_HELP: &str =
    "Explore an area: relevant symbols' source + call paths in one shot (same output\n\
    as the codegraph_explore MCP tool)\n\nOptions:\n\
    \x20 -p, --path <path>     Project path\n\
    \x20 --max-files <number>  Maximum number of files to include source from\n\
    \x20 -h, --help            display help for command\n";

const FAILURE: &str = "Explore failed";

/// Parses `args`, prints the handler's first text on stdout, followed after a blank line by `PARTIAL_INDEX_SIGN`
/// when the answer is not an error and the project root is a partial folder, and returns the exit status:
/// 1 for a usage error, an uninitialized project, a handler error or an I/O failure.
pub fn explore_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match parse_nav_args("explore", args, EXPLORE_OPTIONS, usize::MAX) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if options.options.contains_key("--help") {
        return match write!(
            out,
            "Usage: {PROGRAM_NAME} explore [options] <query...>\n\n{EXPLORE_HELP}"
        ) {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
        };
    }
    if options.positionals.is_empty() {
        let _ = writeln!(err, "error: missing required argument 'query'");
        return 1;
    }
    let root = resolve_project_path(options.options.get("--path").map(String::as_str), cwd);
    if !is_initialized(&root) {
        return nav_error(glyphs, err, &format!(
            "CodeGraph isn't available here — no .codegraph/ index exists in {}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable CodeGraph with '{PROGRAM_NAME} init'.)",
            root.display()
        ));
    }
    let project = match open_nav_project(&root, glyphs, err) {
        Ok(project) => project,
        Err(error) => return nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    };
    let handler_args = explore_handler_args(
        &options.positionals,
        options.options.get("--max-files").map(String::as_str),
    );
    let answer = handle_explore(&project, &handler_args, None);
    let sign = if !answer.is_error && is_partial_folder(&root) {
        format!("\n\n{PARTIAL_INDEX_SIGN}")
    } else {
        String::new()
    };
    let printed = writeln!(
        out,
        "{}{sign}",
        answer.content.first().map_or("", |item| item.text.as_str())
    )
    .map_err(|error| error.to_string());
    match printed.and_then(|()| project.close()) {
        Ok(()) => i32::from(answer.is_error),
        Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    }
}
