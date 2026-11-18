//! `run_cwd_command`: runs a working-directory command word against a supplied directory and streams.

use std::io::Write;
use std::path::Path;

use ::cli_support::Glyphs;

use crate::cwd_route::cwd_route;

/// Runs the command `command` names from `cwd` and returns its exit code, or `None` when the word is not a
/// working-directory command (nothing is written then). The words that route, and the arguments each gets, are
/// `cwd_route`'s. This is the supplied-stream seam: it reads no process stdio and no process working directory,
/// only `cwd`, `out` and `err`.
pub fn run_cwd_command(
    command: &str,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Option<i32> {
    let (routed, routed_args) = cwd_route(command, args)?;
    Some(routed(&routed_args, cwd, glyphs, out, err))
}
