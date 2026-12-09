//! `OpenProjects::roots`.

use super::OpenProjects;
use std::path::PathBuf;

impl OpenProjects {
    /// The canonical root of each row held now, one entry per row, least recently used first; a root held under
    /// two data folders appears once per folder.
    pub fn roots(&self) -> Vec<PathBuf> {
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        table.rows.iter().map(|r| r.root.clone()).collect()
    }
}
