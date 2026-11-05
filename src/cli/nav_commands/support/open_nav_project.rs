//! Read-only project opening and the CLI's partial-rebuild warning.

use crate::cli::Glyphs;
use crate::server::writer::is_rebuild_in_progress;
use crate::shared::PROGRAM_NAME;
use crate::tools::project::IndexedProject;
use std::io::Write;
use std::path::Path;

/// Opens an initialized project; the warning paints only its glyph on stderr
/// (`codegraph.ts:393-398` at `4fdda779`).
pub(crate) fn open_nav_project(
    root: &Path,
    glyphs: &Glyphs,
    err: &mut dyn Write,
) -> Result<IndexedProject, String> {
    let c = &glyphs.colors;
    let project = IndexedProject::open(root)?;
    if is_rebuild_in_progress(root) {
        writeln!(err, "{} An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.", c.paint(c.yellow, glyphs.warn))
            .map_err(|error| error.to_string())?;
    }
    Ok(project)
}
