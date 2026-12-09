//! The partial-rebuild warning (`codegraph.ts:393-398` at `4fdda779`), read in a named data folder.

use ::cli_support::Glyphs;
use ::host_lock::writer::is_rebuild_in_progress_in;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

/// While another live process rebuilds `root`'s index in the data folder `folder` names (a raw `CODEGRAPH_DIR`;
/// None is the default folder, never the process's own `CODEGRAPH_DIR`), writes the warning line on `err`,
/// painting only its glyph; otherwise writes nothing. Stderr keeps a `--json` answer on stdout parseable.
pub(crate) fn warn_rebuild_in_progress(
    root: &Path,
    folder: Option<&str>,
    glyphs: &Glyphs,
    err: &mut dyn Write,
) -> Result<(), String> {
    if !is_rebuild_in_progress_in(root, folder) {
        return Ok(());
    }
    let c = &glyphs.colors;
    writeln!(err, "{} An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.", c.paint(c.yellow, glyphs.warn))
        .map_err(|error| error.to_string())
}
