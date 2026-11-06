//! `GraphQueryManager::traverser`.

use crate::tools::graph::traversal::GraphTraverser;

use super::graph_query_manager::GraphQueryManager;

impl<'a> GraphQueryManager<'a> {
    /// The traverser the queries use, for direct traversals.
    pub fn traverser(&self) -> GraphTraverser<'a> {
        self.traverser
    }
}
