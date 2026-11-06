//! `GraphTraverser::new`.

use crate::tools::graph::reader::GraphReader;

use super::graph_traverser::GraphTraverser;

impl<'a> GraphTraverser<'a> {
    /// A traverser over `reader`.
    pub fn new(reader: &'a dyn GraphReader) -> GraphTraverser<'a> {
        GraphTraverser { reader }
    }
}
