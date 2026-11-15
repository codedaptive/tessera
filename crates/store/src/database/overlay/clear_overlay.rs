//! `LayeredStore::clear_overlay`: empty the overlay and drop its pin, for a rebuild.

use persistence_kit::StoragePredicate;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;
use crate::schema::BASE_CONTENT_REVISION_KEY;

/// Every table an overlay holds rows of. `synthesis_inputs` goes before `files`, whose delete would cascade to it.
const OVERLAY_TABLES: [&str; 11] = [
    "synthesis_inputs",
    "path_tombstones",
    "edge_overrides",
    "reference_overrides",
    "name_segment_vocab",
    "unresolved_refs",
    "edges",
    "search_terms",
    "search_lengths",
    "nodes",
    "files",
];

impl LayeredStore {
    /// Delete every row of the overlay's nodes, edges, references, files, BM25 counts, synthesis inputs, path
    /// tombstones, edge and reference overrides and segment vocabulary, and its pin, in one overlay write transaction: all of it or
    /// none. The layer kind stays, so the file is still an overlay, now unpinned, and reads are
    /// `StoreError::StaleLayer` until `LayeredStore::pin_base`. The base is not touched.
    pub fn clear_overlay(&self) -> Result<(), StoreError> {
        self.overlay.write_transaction(|rows| {
            for table in OVERLAY_TABLES {
                rows.delete(table, &StoragePredicate::IsTrue)
                    .map_err(StoreError::Kit)?;
            }
            rows.delete(
                "project_metadata",
                &text_eq("project_metadata", "key", BASE_CONTENT_REVISION_KEY),
            )
            .map_err(StoreError::Kit)?;
            Ok(())
        })
    }
}
