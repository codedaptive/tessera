//! `IndexedProject::graph`.

use crate::tools::graph::store_reader::StoreGraph;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// The project's graph; `graph().store()` is the store reader under it.
    pub fn graph(&self) -> &StoreGraph {
        &self.graph
    }
}
