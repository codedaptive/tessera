//! `Store::counts`: the index's row counts.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::counts::graph_counts::GraphCounts;
use crate::database::query::text_eq::text_eq;
use crate::database::layered::CountReads;

impl Store {
    /// The number of nodes, edges, files and pending references: four `COUNT(*)`s, the last on the partial `idx_unresolved_pending_id`.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`CountReads for LayeredStore`).
    pub fn counts(&self) -> Result<GraphCounts, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return CountReads::counts(layer);
        }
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
