//! Incremental CLI sync through the sync lane's complete project entry point.

use super::{print_sync_result, with_released_index_writer, INDEX_COMMAND_BUSY_TIMEOUT};
use crate::index_support::IndexOptions;
use ::cli_support::Glyphs;
use ::cli_support::ServeEnv;
use ::shared::git::canonical_with_missing_tail;
use ::store::location::database_path;
use ::store::location::is_initialized;
use ::index::sync_project_index;
use ::index::IndexOptions as SyncOptions;
use ::repo_state::GitVcs;
use std::io::{self, Write};
use std::path::Path;

/// Syncs under the rebuild fence after server release. Quiet suppresses ordinary output and failure diagnostics.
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
    let db_path = canonical_with_missing_tail(&database_path(root));
    with_released_index_writer(root, &db_path, env, || {
        if !options.quiet { writeln!(out, "Syncing CodeGraph")?; }
        let git = GitVcs::default();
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
        if options.quiet { return Ok(i32::from(!result.success)); }
        print_sync_result(&result, g, out, err)?;
        Ok(0)
    })
}
