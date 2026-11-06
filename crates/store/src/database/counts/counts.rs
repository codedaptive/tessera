//! `Store::counts`: the index's row counts.

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::counts::graph_counts::GraphCounts;
use crate::store::database::query::text_eq::text_eq;

impl Store {
    /// The number of nodes, edges, files and pending references: four `COUNT(*)`s, the last on `(status, id)`.
    pub fn counts(&self) -> Result<GraphCounts, StoreError> {
        let count = |table: &str| self.rows().count(table, None).map_err(StoreError::Kit);
        let pending = text_eq("unresolved_refs", "status", "pending");
        Ok(GraphCounts {
            nodes: count("nodes")?,
            edges: count("edges")?,
            files: count("files")?,
            pending_references: self
                .rows()
                .count("unresolved_refs", Some(&pending))
                .map_err(StoreError::Kit)?,
        })
    }
}
