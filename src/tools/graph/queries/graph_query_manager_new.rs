//! `GraphQueryManager::new`.

use crate::tools::graph::reader::GraphReader;
use crate::tools::graph::traversal::GraphTraverser;

use super::graph_query_manager::GraphQueryManager;

impl<'a> GraphQueryManager<'a> {
    /// A query manager over `reader`.
    pub fn new(reader: &'a dyn GraphReader) -> GraphQueryManager<'a> {
        GraphQueryManager {
            reader,
            traverser: GraphTraverser::new(reader),
        }
    }
}
