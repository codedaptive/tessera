//! `affected [files...]`: the test files that depend, directly or transitively, on changed files
//! (`codegraph.ts:3018-3146` at `4fdda779`).

use super::affected_report::affected_report;
use super::normalize_index_path::normalize_index_path;
use crate::nav_commands::support::{nav_error, parse_nav_args, NavArgs};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
use std::io::{Read, Write};
use std::path::Path;

const AFFECTED_OPTIONS: &[&str] = &[
    "-p, --path <path>",
    "--stdin",
    "-d, --depth <number>",
    "-f, --filter <glob>",
    "-j, --json",
    "-q, --quiet",
];

/// Commander's help after the usage line, in its 80-column layout: the filter's description wraps under the
/// description column.
const AFFECTED_HELP: &str = "Find test files affected by changed source files\n\nOptions:\n\
    \x20 -p, --path <path>     Project path\n\
    \x20 --stdin               Read file list from stdin (one per line)\n\
    \x20 -d, --depth <number>  Max dependency traversal depth (default: \"5\")\n\
    \x20 -f, --filter <glob>   Glob for the files that count as tests, matched against\n\
    \x20                       the whole name: \"*_test.go\" matches the file name at\n\
    \x20                       any depth, \"e2e/*.spec.ts\" that folder at any depth,\n\
    \x20                       \"/tests/**/*.py\" from the project root only\n\
    \x20 -j, --json            Output as JSON\n\
    \x20 -q, --quiet           Only output file paths, no decoration\n\
    \x20 -h, --help            display help for command\n";

const FAILURE: &str = "Affected analysis failed";

/// Parses `args`, reads more changed files from `input` under `--stdin`, prints the affected test files on
/// stdout and returns the exit status: 1 for a usage error, an uninitialized project, a malformed `--filter`,
/// or a failure to read, open, query, print or close; 0 otherwise, also when no changed file is given.
pub fn affected_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    input: &mut dyn Read,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match parse_nav_args("affected", args, AFFECTED_OPTIONS, usize::MAX) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if options.options.contains_key("--help") {
        return match write!(out, "Usage: {PROGRAM_NAME} affected [options] [files...]\n\n{AFFECTED_HELP}") {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
        };
    }
    let root = resolve_project_path(options.options.get("--path").map(String::as_str), cwd);
    if !is_initialized(&root) {
        return nav_error(glyphs, err, &format!("CodeGraph not initialized in {}", root.display()));
    }
    let changed = match changed_files(&options, &root, input) {
        Ok(changed) => changed,
        Err(error) => return nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    };
    match affected_report(&changed, &options, &root, glyphs, out, err) {
        Ok(()) => 0,
        Err(message) => nav_error(glyphs, err, &message),
    }
}

/// The positional files, then under `--stdin` each trimmed non-empty line of `input`, all normalized to the
/// index's form with the blank ones dropped.
fn changed_files(options: &NavArgs, root: &Path, input: &mut dyn Read) -> Result<Vec<String>, String> {
    let mut files = options.positionals.clone();
    if options.options.contains_key("--stdin") {
        let mut text = String::new();
        input.read_to_string(&mut text).map_err(|error| error.to_string())?;
        files.extend(text.split('\n').map(str::trim).filter(|line| !line.is_empty()).map(String::from));
    }
    Ok(files
        .iter()
        .map(|file| normalize_index_path(file, root))
        .filter(|file| !file.is_empty())
        .collect())
}
