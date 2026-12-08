//! One supervised build through sync's complete project entry point.

use super::{with_command_supervision, INDEX_COMMAND_BUSY_TIMEOUT};
use crate::index_support::{phase_line, verbose_progress};
use ::cli_support::Glyphs;
use ::cli_support::ServeEnv;
use ::index::build_project_index;
use ::index::IndexOptions;
use ::index::IndexResult;
use ::shared::git::default_vcs;
use std::io::{self, Write};
use std::path::Path;
use std::time::Instant;

/// Runs the owner-composed indexer and surfaces its sidecar warnings. No store or sidecar is opened here.
/// The caller selects `db_path`, owns writer locks and performs any required discard before this build.
/// Progress goes to `out`: `verbose` prints timestamped progress; otherwise `phase_lines` prints a dim rail line
/// before the build and the fork's plain line for each new phase; with neither, nothing. A progress write failure
/// fails the build once it returns.
pub(crate) fn build_index(
    label: &str, root: &Path, db_path: &Path, verbose: bool, phase_lines: bool, env: &ServeEnv,
    g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<IndexResult> {
    with_command_supervision(label, env, db_path, |pulse| {
        let start = Instant::now();
        let mut state = (None, -1);
        let mut last_phase = None;
        let phase_lines = phase_lines && !verbose;
        let mut output_error = None;
        if phase_lines {
            output_error = writeln!(out, "{}", g.colors.paint(g.colors.dim, g.rail)).err();
        }
        let git = default_vcs();
        // An absent scan override makes the build load the root's config; the CLI does not load it separately.
        let options = IndexOptions { git: Some(&git), ..IndexOptions::default() };
        let indexed = build_project_index(root, db_path, &options, INDEX_COMMAND_BUSY_TIMEOUT, &mut |p| {
            pulse();
            if output_error.is_some() { return; }
            if verbose {
                output_error = verbose_progress(&mut state, start.elapsed().as_secs_f64(), p, g, out).err();
            } else if phase_lines {
                output_error = phase_line(&mut last_phase, p, out).err();
            }
        }, None);
        let result = match indexed {
            Ok(result) => result,
            Err(error) => {
                for warning in &error.warnings { let _ = writeln!(err, "{} {warning}", g.warn); }
                return Err(error.to_string());
            }
        };
        for warning in &result.warnings {
            writeln!(err, "{} {warning}", g.warn).map_err(|e| e.to_string())?;
        }
        if let Some(error) = output_error { return Err(error.to_string()); }
        Ok(result)
    }).map_err(io::Error::other)
}
