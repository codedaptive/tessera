//! `IndexedProject` as the server's `ProjectHandle`.

use std::path::Path;

use crate::server::projects::ProjectHandle;

use super::indexed_project::IndexedProject;

impl ProjectHandle for IndexedProject {
    fn root(&self) -> &Path {
        &self.root
    }
}
