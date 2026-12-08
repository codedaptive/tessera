//! `OpenProjects::open`.

use super::{OpenProjects, ProjectHandle};
use std::path::Path;
use std::sync::Arc;

impl OpenProjects {
    /// The project at `root` (any spelling) from the server's own data folder (the process's `CODEGRAPH_DIR`),
    /// as `open_in` gives it: the row keyed by its canonical root and the server's folder, opened now with the
    /// table's opener if the table does not hold it, and marked used now.
    pub fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
        self.open_in(root, std::env::var("CODEGRAPH_DIR").ok().as_deref())
    }
}
