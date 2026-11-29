//! `implementations_command`: `codegraph implementations <symbol>` (fork 4fdda779 src/bin/codegraph.ts:2905-3006).

use super::super::signed_answer;
use super::super::support::{nav_error, open_nav_project, parse_nav_args};
use super::{implementations_help, IMPLEMENTATIONS_OPTIONS};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::store::location::is_initialized;
use std::io::Write;
use std::path::Path;

/// Lists the types that implement or extend a trait, interface or class; returns the exit code. Argument errors
/// print Commander's message; an uninitialized project and any failure print the error glyph and return 1
/// (fork 2916-2919, 3002-3005). From a partial folder an exit-0 answer is followed by the partial sign, through
/// `signed_answer`.
pub fn implementations_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match parse_nav_args("implementations", args, IMPLEMENTATIONS_OPTIONS, 1) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if options.options.contains_key("--help") {
        return match write!(out, "{}", implementations_help()) {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("implementations failed: {error}")),
        };
    }
    if options.positionals.is_empty() {
        let _ = writeln!(err, "error: missing required argument 'symbol'");
        return 1;
    }
    let root = resolve_project_path(options.options.get("--path").map(String::as_str), cwd);
    if !is_initialized(&root) {
        return nav_error(glyphs, err, &format!("CodeGraph not initialized in {}", root.display()));
    }
    let project = match open_nav_project(&root, glyphs, err) {
        Ok(project) => project,
        Err(error) => return nav_error(glyphs, err, &format!("implementations failed: {error}")),
    };
    match signed_answer("implementations", project, &root, &options, glyphs, out, err) {
        Ok(status) => status,
        Err(error) => nav_error(glyphs, err, &format!("implementations failed: {error}")),
    }
}
