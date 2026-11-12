//! One supervised build through sync's complete project entry point.

use super::{with_command_supervision, INDEX_COMMAND_BUSY_TIMEOUT};
use crate::index_support::verbose_progress;
use ::cli_support::Glyphs;
use ::cli_support::ServeEnv;
use ::index::build_project_index;
use ::index::IndexOptions;
use ::index::IndexResult;
use ::repo_state::GitVcs;
use std::io::{self, Write};
use std::path::Path;
use std::time::Instant;

/// Runs the owner-composed indexer and surfaces its sidecar warnings. No store or sidecar is opened here.
/// The caller selects `db_path`, owns writer locks and performs any required discard before this build.
pub(crate) fn build_index(
    label: &str, root: &Path, db_path: &Path, verbose: bool, env: &ServeEnv,
    g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<IndexResult> {
    with_command_supervision(label, env, db_path, |pulse| {
        let start = Instant::now();
        let mut state = (None, -1);
        let mut output_error = None;
        let git = GitVcs::default();
        // An absent scan override makes the build load the root's config; the CLI does not load it separately.
        let options = IndexOptions { git: Some(&git), ..IndexOptions::default() };
        let indexed = build_project_index(root, db_path, &options, INDEX_COMMAND_BUSY_TIMEOUT, &mut |p| {
            pulse();
            if verbose && output_error.is_none() {
                output_error = verbose_progress(&mut state, start.elapsed().as_secs_f64(), p, g, out).err();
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
