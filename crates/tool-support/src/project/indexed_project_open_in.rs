//! `IndexedProject::open_in`.

use std::path::Path;

use ::shared::git::canonical_path;
use ::store::location::database_path_in;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// Open the index of the project at `root` for reading from the data folder `folder`, the folder name the request
    /// carries (spec rule 39): the database at `database_path_in(root, folder)`, opened by `open_at` with the sidecar
    /// beside it. None or blank is the store's default folder, as `database_path_in` gives it. The server process's own
    /// data-folder variable is never read. The error is `open_at`'s, naming the database in that folder.
    pub fn open_in(root: &Path, folder: Option<&str>) -> Result<IndexedProject, String> {
        let root = canonical_path(root);
        let db_path = database_path_in(&root, folder);
        IndexedProject::open_at(root, db_path)
    }
}
