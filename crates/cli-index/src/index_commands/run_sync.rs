//! Incremental CLI sync: the machine server's builder syncs the project, the CLI reaching or starting the server
//! as every routed command does; the CLI never writes the index itself (server spec rule 40).

use super::print_sync_result;
use crate::index_support::IndexOptions;
use ::builder::SyncAnswer;
use ::cli_support::Glyphs;
use ::cli_support::ServeEnv;
use ::server_host::control::{request_project_sync, ControlFailure};
use ::store::location::is_initialized;
use std::io::{self, Write};
use std::path::Path;

/// Asks the machine server's builder to sync `root` (`request_project_sync`) and prints its answer. The state dir
/// comes from `state_dir_for_serve`: its `CODEGRAPH_NO_DAEMON` notice goes to `err`, and a state dir that cannot be
/// named is the returned failure. A failed request is the returned failure, which the dispatcher prints; the
/// server's not-initialized answer prints the not-initialized line and exits 1, as the local check does. Quiet
/// suppresses ordinary output, the notices and failure diagnostics. The not-initialized glyph is red, as the fork's
/// `error` helper prints it (codegraph.ts:1102).
pub(crate) fn run_sync(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    if !is_initialized(root) {
        return not_initialized(root, options, g, err);
    }
    let state = if options.quiet { env.state_dir_for_serve(&mut io::sink()) } else { env.state_dir_for_serve(err) }
        .map_err(io::Error::other)?;
    match request_project_sync(&state, root, !options.quiet) {
        Ok(answer) => {
            if !options.quiet { writeln!(out, "Syncing CodeGraph")?; }
            report(&answer, options, g, out, err)
        }
        Err(ControlFailure::Failed(message)) => Err(io::Error::other(message)),
        Err(ControlFailure::NotInitialized) => not_initialized(root, options, g, err),
    }
}

/// The not-initialized line (unless quiet) and exit 1.
fn not_initialized(root: &Path, options: &IndexOptions, g: &Glyphs, err: &mut dyn Write) -> io::Result<i32> {
    if !options.quiet { writeln!(err, "{} CodeGraph not initialized in {}", g.colors.paint(g.colors.red, g.err), root.display())?; }
    Ok(1)
}

/// Quiet: the exit status alone; otherwise the printed summary, or the failure it returns.
pub(super) fn report(answer: &SyncAnswer, options: &IndexOptions, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<i32> {
    if options.quiet { return Ok(i32::from(!answer.success)); }
    print_sync_result(answer, g, out, err)?;
    Ok(0)
}
