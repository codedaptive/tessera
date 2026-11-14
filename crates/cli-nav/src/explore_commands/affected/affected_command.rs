//! `affected [files...]`: the test files that depend, directly or transitively, on changed files
//! (`codegraph.ts:3018-3146` at `4fdda779`).

use super::affected_filter_matcher::affected_filter_matcher;
use super::collect_affected_tests::collect_affected_tests;
use super::normalize_index_path::normalize_index_path;
use super::print_affected::print_affected;
use crate::nav_commands::support::{js_parse_int, nav_error, open_nav_project, parse_nav_args, NavArgs};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::graph::graph::queries::GraphQueryManager;
use ::shared::{is_test_path, PROGRAM_NAME};
use ::store::location::is_initialized;
use ::tool_support::project::IndexedProject;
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
    let quiet = options.options.contains_key("--quiet");
    if changed.is_empty() {
        if quiet {
            return 0;
        }
        let c = &glyphs.colors;
        let info = c.paint(c.blue, glyphs.info);
        return match writeln!(out, "{info} No files provided. Use file arguments or --stdin.") {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
        };
    }
    // An empty `--filter` is no filter, as the fork's truthiness test reads it.
    let filter = match options.options.get("--filter").filter(|p| !p.is_empty()) {
        None => None,
        Some(pattern) => match affected_filter_matcher(pattern) {
            Ok(matcher) => Some(matcher),
            Err(error) => {
                return nav_error(glyphs, err, &format!("Invalid --filter pattern \"{pattern}\": {error}"));
            }
        },
    };
    let is_test = |path: &str| filter.as_ref().map_or_else(|| is_test_path(path), |matches| matches(path));
    let reported = open_nav_project(&root, glyphs, err)
        .and_then(|project| report(project, &changed, &options, &is_test, glyphs, out));
    match reported {
        Ok(()) => 0,
        Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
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

/// Walks the dependents of `changed` to `--depth` (`parseInt` of it, `"5"` when absent or empty), fails on
/// the first store error the reads met, prints the report and closes the project.
fn report(
    project: IndexedProject,
    changed: &[String],
    options: &NavArgs,
    is_test: &dyn Fn(&str) -> bool,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<(), String> {
    let depth = options.options.get("--depth").filter(|d| !d.is_empty()).map_or("5", String::as_str);
    let queries = GraphQueryManager::new(project.graph());
    let (tests, traversed) =
        collect_affected_tests(changed, js_parse_int(depth), is_test, &mut |file| queries.get_file_dependents(file));
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    let json = options.options.contains_key("--json");
    let quiet = options.options.contains_key("--quiet");
    print_affected(changed, &tests, traversed, json, quiet, glyphs, out).map_err(|error| error.to_string())?;
    project.close()
}
