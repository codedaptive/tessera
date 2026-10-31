//! `serve`: the stdio MCP server an agent launches for itself.

use super::serve_info_text::SERVE_INFO_TEXT;
use super::serve_tty_text::SERVE_TTY_TEXT;
use super::{glyphs_for_terminal, parse_serve_args};
use crate::server::allowlist::ToolAllowlist;
use crate::server::anchor::resolve_repo_anchor;
use crate::server::focus::normalise_focus_args;
use crate::server::git::resolve_path;
use crate::server::protocol::{serve_lines, Session, ToolRegistry};
use std::io::{BufRead, Write};
use std::path::Path;

/// Runs `serve` with `args` (after the command name) and returns the exit code. `cwd` is the working
/// directory, `registry` the tools to serve, `tools_env` this process's `CODEGRAPH_MCP_TOOLS` (None when unset),
/// `interactive` whether stdin is a terminal; `input` and `output` are the MCP client's stdio and `errors` is
/// stderr.
///
/// In order: an option error, then a refused `--focus` value (checked before anything starts, so no session
/// runs with a focus it could not use), print the message and give 1; a refusal or failure of ours starts
/// with the error glyph, as the fork's `error()` prints it (`glyphs_for_terminal`). Without `--mcp` the info
/// text is printed and the result is 0. On a terminal the explanation is printed instead of waiting for
/// JSON-RPC, 0. Otherwise the launch directory (`-p`, resolved against `cwd`, or `cwd`) fixes the repo anchor
/// and the session serves `input` until it closes: 0, or 1 when reading or writing fails. The session's tool
/// allowlist is `tools_env` (`ToolAllowlist::untold`).
pub fn serve_command(
    args: &[String],
    cwd: &Path,
    registry: ToolRegistry,
    tools_env: Option<&str>,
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
        Err(refused) => return fail(errors, &format!("{} {refused}", glyphs_for_terminal().err)),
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
    let allowlist = ToolAllowlist::untold(tools_env);
    let session = Session::new(Some(resolve_repo_anchor(&launch_dir)), &focus, registry)
        .with_allowlist(allowlist);
    match serve_lines(&session, input, output) {
        Ok(()) => 0,
        Err(e) => fail(errors, &format!("{} {e}", glyphs_for_terminal().err)),
    }
}

/// Writes `message` and a newline to stderr; the exit code of a refused or failed `serve`.
fn fail(errors: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(errors, "{message}");
    1
}
