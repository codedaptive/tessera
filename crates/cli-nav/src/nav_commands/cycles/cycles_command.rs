//! `cycles [path]`: circular imports between files (fork 4fdda779 src/bin/codegraph.ts:3160-3199).

use super::super::support::{nav_error, open_nav_project, parse_nav_args};
use super::{answer_cycles, cycles_help, CYCLES_OPTIONS};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::store::location::is_initialized;
use std::io::Write;
use std::path::Path;

/// Runs `cycles` with the arguments after the command name. A parse error goes to stderr unpainted, `--help`
/// prints the help, and a project without an index, a failed open or a failed read is an error line on stderr
/// with a red glyph.
/// Returns the exit status: 1 when there are cycles or on any error, else 0.
pub fn cycles_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let options = match parse_nav_args("cycles", args, CYCLES_OPTIONS, 1) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if options.options.contains_key("--help") {
        return match write!(out, "{}", cycles_help()) {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("cycles failed: {error}")),
        };
    }
    let root = resolve_project_path(options.positionals.first().map(String::as_str), cwd);
    if !is_initialized(&root) {
        return nav_error(
            glyphs,
            err,
            &format!("CodeGraph not initialized in {}", root.display()),
        );
    }
    let project = match open_nav_project(&root, glyphs, err) {
        Ok(project) => project,
        Err(error) => return nav_error(glyphs, err, &format!("cycles failed: {error}")),
    };
    let answered = answer_cycles(&project, &options, glyphs, out);
    // The fork closes the index in `finally` (3193-3195), so it closes on either path; a failed close reaches the
    // same `catch` (3196-3198), and like a throw from `finally` it replaces the answer's own error.
    let closed = project.close();
    match closed.and_then(|()| answered) {
        Ok(status) => status,
        Err(error) => nav_error(glyphs, err, &format!("cycles failed: {error}")),
    }
}
