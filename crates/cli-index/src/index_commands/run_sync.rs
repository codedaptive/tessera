//! Incremental CLI sync: the running server's builder syncs the project when it routes the request; otherwise the
//! CLI syncs in process through the sync lane's complete project entry point.

use super::{print_sync_result, with_released_index_writer, INDEX_COMMAND_BUSY_TIMEOUT};
use crate::index_support::IndexOptions;
use ::builder::SyncAnswer;
use ::cli_support::effective_home;
use ::cli_support::Glyphs;
use ::cli_support::ServeEnv;
use ::server_host::control::request_project_sync;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::ServerPaths;
use ::shared::git::{canonical_with_missing_tail, default_vcs};
use ::store::location::database_path;
use ::store::location::is_initialized;
use ::index::sync_project_index;
use ::index::IndexOptions as SyncOptions;
use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

/// How long the server's hello may take before the CLI syncs in process, as the fork's `HELLO_TIMEOUT_MS`
/// (fork 4fdda779 src/extensions/host/builder/cli-route.ts:93): a server silent past it is taken as absent.
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);

/// Asks the server's builder to sync `root` and prints its answer; when the server does not route the sync, syncs
/// under the rebuild fence after server release. Quiet suppresses ordinary output and failure diagnostics.
/// The owner entry contract has no pending-only recovery; this command emits no pending-reference summary.
/// The not-initialized glyph is red, as the fork's `error` helper prints it (codegraph.ts:1102).
pub(crate) fn run_sync(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    if !is_initialized(root) {
        if !options.quiet { writeln!(err, "{} CodeGraph not initialized in {}", g.colors.paint(g.colors.red, g.err), root.display())?; }
        return Ok(1);
    }
    match routed_sync(root, env) {
        Some(answer) => {
            if !options.quiet { writeln!(out, "Syncing CodeGraph")?; }
            report(&answer.map_err(io::Error::other)?, options, g, out, err)
        }
        None => sync_in_process(root, options, env, g, out, err),
    }
}

/// The server builder's answer for `root`, or None when there is no server state dir, no server answers or the
/// server does not route the sync (`request_project_sync`).
fn routed_sync(root: &Path, env: &ServeEnv) -> Option<Result<SyncAnswer, String>> {
    let state = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), effective_home(env).as_deref()).ok()?;
    request_project_sync(&ServerPaths::for_state_dir(&state)?, root, HELLO_TIMEOUT)
}

/// The sync lane's in-process sync of `root`, holding the released index writer.
fn sync_in_process(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let db_path = canonical_with_missing_tail(&database_path(root));
    with_released_index_writer(root, &db_path, env, || {
        if !options.quiet { writeln!(out, "Syncing CodeGraph")?; }
        let git = default_vcs();
        let settings = SyncOptions { git: Some(&git), ..SyncOptions::default() };
        let result = match sync_project_index(root, &db_path, &settings, INDEX_COMMAND_BUSY_TIMEOUT, &mut |_| {}, None) {
            Ok(result) => result,
            Err(error) => {
                if !options.quiet {
                    for warning in &error.warnings { writeln!(err, "{} {warning}", g.warn)?; }
                }
                return Err(io::Error::other(error));
            }
        };
        report(&SyncAnswer::from(&result), options, g, out, err)
    })
}

/// Quiet: the exit status alone; otherwise the printed summary, or the failure it returns.
pub(super) fn report(answer: &SyncAnswer, options: &IndexOptions, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<i32> {
    if options.quiet { return Ok(i32::from(!answer.success)); }
    print_sync_result(answer, g, out, err)?;
    Ok(0)
}
