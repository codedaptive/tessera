//! `LayeredStore::clear_overlay_removing`: empty the overlay, drop its pin and delete named metadata, for a rebuild.

use persistence_kit::StoragePredicate;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::writes::check_removed_metadata::check_removed_metadata;
use crate::database::writes::delete_metadata::delete_metadata;
use crate::schema::{BASE_CONTENT_REVISION_KEY, OVERLAY_TABLES};

impl LayeredStore {
    /// Delete every row of the overlay's nodes, edges, references, files, BM25 counts, synthesis inputs, path
    /// tombstones, edge and reference overrides and segment vocabulary, its pin, and its metadata row for each key
    /// of `removed`, in one overlay write transaction: all of it or none. A reserved key in `removed` is
    /// `StoreError::ReservedMetadataKey` before anything is deleted. The layer kind and other metadata stay, so the
    /// file is still an overlay, now unpinned, and reads are `StoreError::StaleLayer` until `write_batch_pinned` (or a
    /// `write_batch_with_metadata` carrying the pin) sets a pin. The base is not touched, so a removed key's merged
    /// read falls through to the base (server spec rule 11: the sync writes only to the overlay).
    pub fn clear_overlay_removing(&self, removed: &[&str]) -> Result<(), StoreError> {
        check_removed_metadata(&[], removed)?;
        self.overlay.write_transaction(|rows| {
            for table in OVERLAY_TABLES {
                rows.delete(table, &StoragePredicate::IsTrue)
                    .map_err(StoreError::Kit)?;
            }
            delete_metadata(rows, BASE_CONTENT_REVISION_KEY)?;
            for key in removed {
                delete_metadata(rows, key)?;
            }
            Ok(())
        })
    }
}
