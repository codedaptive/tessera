//! `IndexedProject::open_overlay_in`.

use std::path::{Path, PathBuf};

use ::store::location::database_path_in;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// Open, for reading, the overlay at `overlay_root` over its base stack `bases`, top first, as `open_overlay`
    /// does, with every layer's database, bases included, in the data folder `folder` the request carries (spec rule
    /// 39): `database_path_in(layer root, folder)`, None or blank being the store's default folder. A layer with no index in that
    /// folder is refused as no index; no other folder is tried. An empty `bases` opens `overlay_root` as a plain index
    /// (`open_in`). The server process's own data-folder variable is never read.
    pub fn open_overlay_in(
        overlay_root: &Path,
        bases: &[PathBuf],
        folder: Option<&str>,
    ) -> Result<IndexedProject, String> {
        IndexedProject::open_overlay_at(overlay_root, bases, &|root| database_path_in(root, folder))
    }
}
