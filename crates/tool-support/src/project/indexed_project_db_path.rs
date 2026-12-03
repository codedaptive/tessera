//! `IndexedProject::db_path`.

use std::path::Path;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// The index database file the project reads: on an overlay, the overlay file.
    pub fn db_path(&self) -> &Path {
        &self.db_path
    }
}
