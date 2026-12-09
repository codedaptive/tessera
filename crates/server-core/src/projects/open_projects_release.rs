//! `OpenProjects::release`.

use super::OpenProjects;
use crate::anchor::server_data_folder;
use std::path::Path;

impl OpenProjects {
    /// Lets go of the project at `root` (any spelling) in the server's own data folder (the process's
    /// `CODEGRAPH_DIR`), as `release_in` does; the root's rows in other folders stay. True when the table held it.
    pub fn release(&self, root: &Path) -> bool {
        self.release_in(root, server_data_folder().as_deref())
    }
}
