//! `serve`: the stdio MCP server an agent launches for itself.

use super::parse_serve_args;
use super::serve_info_text::SERVE_INFO_TEXT;
use super::serve_tty_text::SERVE_TTY_TEXT;
use crate::server::anchor::resolve_repo_anchor;
use crate::server::focus::normalise_focus_args;
use crate::server::git::resolve_path;
use crate::server::protocol::{serve_lines, Session, ToolRegistry};
use std::io::{BufRead, Write};
use std::path::Path;

/// The fork's error glyph (its Unicode set), which prefixes a refused `--focus` as its `error()` prints it.
const ERROR_GLYPH: &str = "✗";

/// Runs `serve` with `args` (after the command name) and returns the exit code. `cwd` is the working
/// directory, `registry` the tools to serve, `interactive` whether stdin is a terminal; `input` and `output`
/// are the MCP client's stdio and `errors` is stderr.
///
/// In order: an option error, then a refused `--focus` value (checked before anything starts, so no session
/// runs with a focus it could not use), print the message and give 1. Without `--mcp` the info text is
/// printed and the result is 0. On a terminal the explanation is printed instead of waiting for JSON-RPC, 0.
/// Otherwise the launch directory (`-p`, resolved against `cwd`, or `cwd`) fixes the repo anchor and the
/// session serves `input` until it closes: 0, or 1 when reading or writing fails.
pub fn serve_command(
    args: &[String],
    cwd: &Path,
    registry: ToolRegistry,
    interactive: bool,
    input: impl BufRead,
    output: impl Write,
    errors: &mut dyn Write,
) -> i32 {
    let options = match parse_serve_args(args) {
        Ok(options) => options,
        Err(message) => return fail(errors, &message),
    };
    let focus = match normalise_focus_args(&options.focus) {
        Ok(focus) => focus,
        Err(refused) => return fail(errors, &format!("{ERROR_GLYPH} {refused}")),
    };
    if !options.mcp {
        let _ = errors.write_all(SERVE_INFO_TEXT.as_bytes());
        return 0;
    }
    if interactive {
        let _ = errors.write_all(SERVE_TTY_TEXT.as_bytes());
        return 0;
    }
    let launch_dir = match &options.path {
        Some(path) => resolve_path(cwd, Path::new(path)),
        None => cwd.to_path_buf(),
    };
    let session = Session::new(Some(resolve_repo_anchor(&launch_dir)), &focus, registry);
    match serve_lines(&session, input, output) {
        Ok(()) => 0,
        Err(e) => fail(errors, &format!("{ERROR_GLYPH} {e}")),
    }
}

/// Writes `message` and a newline to stderr; the exit code of a refused or failed `serve`.
fn fail(errors: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(errors, "{message}");
    1
}
