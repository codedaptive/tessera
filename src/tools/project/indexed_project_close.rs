//! `IndexedProject::close`.

use std::sync::PoisonError;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// Drop the sidecar reader and close the store reader, reporting the store's answer. The server's table closes
    /// a project by dropping its last reference, which does the same without the report.
    pub fn close(self) -> Result<(), String> {
        drop(
            self.search
                .into_inner()
                .unwrap_or_else(PoisonError::into_inner),
        );
        self.graph.close().map_err(|err| err.to_string())
    }
}
