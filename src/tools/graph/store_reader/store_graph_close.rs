//! `StoreGraph::close`.

use crate::store::StoreError;

use super::store_graph::StoreGraph;

impl StoreGraph {
    /// Close the reader (`Store::close`) and report the Kit's answer. Dropping the graph closes it just as well.
    pub fn close(self) -> Result<(), StoreError> {
        self.store.close()
    }
}
