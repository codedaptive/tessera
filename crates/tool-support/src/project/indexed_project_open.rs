//! `IndexedProject::open`.

use std::path::Path;

use ::shared::git::canonical_path;
use ::store::location::database_path;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// Open the index of the project at `root` for reading: the database at `database_path(root)` (the data folder
    /// the server process's `CODEGRAPH_DIR` names, `CCTING_DIR` once its lane renames it),
    /// opened by `open_at` with its sidecar and the root's name tokens.
    /// This is a plain index; `open_overlay` opens an overlay over its base stack, and `open_in` opens the index in a
    /// named data folder.
    ///
    /// The error is `open_at`'s: "Could not open the Ting database at <path>: <reason>." when there is no index
    /// file, it is not a Tessera index of this format, or it cannot be read.
    pub fn open(root: &Path) -> Result<IndexedProject, String> {
        let root = canonical_path(root);
        let db_path = database_path(&root);
        IndexedProject::open_at(root, db_path)
    }
}
