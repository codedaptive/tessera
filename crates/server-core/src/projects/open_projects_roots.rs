//! `OpenProjects::roots`.

use super::OpenProjects;
use std::path::PathBuf;

impl OpenProjects {
    /// The canonical roots of the projects held now, least recently used first.
    pub fn roots(&self) -> Vec<PathBuf> {
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        table.rows.iter().map(|r| r.root.clone()).collect()
    }
}
