//! Read-only project opening for the navigation commands that read the index themselves.

use super::warn_rebuild_in_progress;
use ::cli_support::Glyphs;
use ::tool_support::project::IndexedProject;
use std::io::Write;
use std::path::Path;

/// Opens an initialized project, then prints `warn_rebuild_in_progress`'s warning on stderr
/// (`codegraph.ts:393-398` at `4fdda779`).
pub(crate) fn open_nav_project(
    root: &Path,
    glyphs: &Glyphs,
    err: &mut dyn Write,
) -> Result<IndexedProject, String> {
    let project = IndexedProject::open(root)?;
    warn_rebuild_in_progress(root, glyphs, err)?;
    Ok(project)
}
