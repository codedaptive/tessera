//! `IndexedProject` as the server's `ProjectHandle`.

use std::path::Path;

use ::server_core::projects::ProjectHandle;

use super::indexed_project::IndexedProject;

impl ProjectHandle for IndexedProject {
    fn root(&self) -> &Path {
        &self.root
    }
}
