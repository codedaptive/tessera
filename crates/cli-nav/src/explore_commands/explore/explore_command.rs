//! `explore <query...>`: the codegraph_explore answer on the command line (`codegraph.ts:1585-1619` at
//! `4fdda779`), asked of the machine server (server spec rule 39).

use super::explore_handler_args::explore_handler_args;
use crate::nav_commands::support::{nav_error, parse_nav_args, warn_rebuild_in_progress};
use ::cli_support::ask_server_tool;
use ::cli_support::nearest_codegraph_folder;
use ::cli_support::ControlFailure;
use ::cli_support::Glyphs;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use serde_json::Value;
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

/// Parses `args` and sends `codegraph_explore` for the nearest index data folder at or above the path
/// (`nearest_codegraph_folder`, which opens no database; also the call's `projectPath`, launch dir and index root)
/// through `ask_server_tool`, after printing `warn_rebuild_in_progress`'s warning on stderr while another process
/// rebuilds the index. Prints the answer's first text on stdout, followed after a blank line by `PARTIAL_INDEX_SIGN`
/// when the answer is not an error and carries the server's sign item (a partial folder's), and returns the exit
/// status: 1 for a usage error, no data folder or one the server finds not initialized (both the guidance naming
/// the path), a server that cannot be named, reached or asked or cannot open the index (the why on stderr), a tool
/// error or an I/O failure.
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
    let path = options.options.get("--path").map(String::as_str).filter(|path| !path.is_empty());
    let start = resolve_path(cwd, Path::new(path.unwrap_or(".")));
    let not_available = format!(
        "CodeGraph isn't available here — no .codegraph/ index exists in {}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable CodeGraph with '{PROGRAM_NAME} init'.)",
        start.display()
    );
    let Some(root) = nearest_codegraph_folder(&start) else {
        return nav_error(glyphs, err, &not_available);
    };
    if let Err(error) = warn_rebuild_in_progress(&root, glyphs, err) {
        return nav_error(glyphs, err, &format!("{FAILURE}: {error}"));
    }
    let mut arguments = explore_handler_args(
        &options.positionals,
        options.options.get("--max-files").map(String::as_str),
    );
    arguments.insert("projectPath".to_string(), Value::String(root.to_string_lossy().into_owned()));
    let answer = match ask_server_tool(&|name| std::env::var(name).ok(), "codegraph_explore", arguments, &root, &root, err) {
        Ok(answer) => answer,
        Err(ControlFailure::NotInitialized) => return nav_error(glyphs, err, &not_available),
        Err(ControlFailure::Failed(why)) => return nav_error(glyphs, err, &format!("{FAILURE}: {why}")),
    };
    let sign = if !answer.is_error && answer.content.iter().skip(1).any(|item| item.text == PARTIAL_INDEX_SIGN) {
        format!("\n\n{PARTIAL_INDEX_SIGN}")
    } else {
        String::new()
    };
    match writeln!(
        out,
        "{}{sign}",
        answer.content.first().map_or("", |item| item.text.as_str())
    ) {
        Ok(()) => i32::from(answer.is_error),
        Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    }
}
