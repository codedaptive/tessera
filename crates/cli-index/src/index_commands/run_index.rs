//! Full rebuild of exactly the selected project, never an explicit path's ancestor.

use super::build_index;
use super::effective_home;
use ::cli_support::index_commands::resolve_project_path;
use super::update_index_error_log;
use super::with_released_index_writer;
use crate::index_support::print_index_result;
use crate::index_support::{IndexOptions, LogStyle};
use ::cli_support::Glyphs;
use ::cli_support::ServeEnv;
use ::server_core::anchor::unsafe_index_root_reason;
use ::shared::git::canonical_with_missing_tail;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use ::store::location::database_path;
use ::store::location::is_initialized;
use ::index::discard_project_index;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Applies the explicit-path refusal, then holds the rebuild fence and writer through discard/build.
/// Quiet wins over verbose but never hides admission or release-failure diagnostics.
/// Admission lines colour their glyph as the fork's `error`/`info` helpers do (codegraph.ts:1008-1018).
pub(crate) fn run_index(
    cwd: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let c = &g.colors;
    let root: PathBuf = match options.path.as_deref().filter(|p| !p.is_empty()) {
        Some(path) => resolve_path(cwd, Path::new(path)),
        None => resolve_project_path(None, cwd),
    };
    if let Some(reason) = unsafe_index_root_reason(&root, effective_home(env).as_deref()).filter(|_| !options.force) {
        writeln!(err, "{} Refusing to index {} — it looks like {reason}. Pass --force to override.", c.paint(c.red, g.err), root.display())?;
        return Ok(1);
    }
    if !is_initialized(&root) {
        writeln!(err, "{} CodeGraph not initialized in {}", c.paint(c.red, g.err), root.display())?;
        let ancestor = resolve_project_path(options.path.as_deref(), cwd);
        if ancestor != root {
            writeln!(out, "{} The nearest initialized project is {} — pass that path to rebuild it, or run \"{PROGRAM_NAME} init\" in {} to index it on its own.",
                c.paint(c.blue, g.info), ancestor.display(), root.display())?;
        } else {
            writeln!(out, "{} Run \"{PROGRAM_NAME} init\" first", c.paint(c.blue, g.info))?;
        }
        return Ok(1);
    }
    // Deleting a database can change the owner's location choice; keep its selected folder through cleanup.
    let db_path = canonical_with_missing_tail(&database_path(&root));
    with_released_index_writer(&root, &db_path, env, || {
        rebuild_selected_index(&root, &db_path, options, env, g, out, err)
    })
}

/// Performs the destructive work and reporting only after admission and exclusive writer ownership.
fn rebuild_selected_index(
    root: &Path, db_path: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let mut data_dir = db_path.to_path_buf();
    data_dir.pop();
    let discarded = discard_project_index(db_path).map_err(|error| io::Error::other(format!(
        "Could not rebuild the index — the database file is in use ({error}). Stop any running CodeGraph MCP server/daemon for this project and retry, or remove the {} directory and run \"{PROGRAM_NAME} init\".", data_dir.display())))?;
    if let Some(warning) = discarded { writeln!(err, "{} {warning}", g.warn)?; }
    if !options.quiet { writeln!(out, "Indexing project")?; }
    let result = build_index("index", root, db_path, options.verbose && !options.quiet, false, env, g, out, err)?;
    if options.quiet { return Ok(i32::from(!result.success)); }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    update_index_error_log(&data_dir, &result, now)?;
    print_index_result(&result, true, LogStyle::Plain, g, out)?;
    if !result.success { return Ok(1); }
    writeln!(out, "Done")?;
    Ok(0)
}
