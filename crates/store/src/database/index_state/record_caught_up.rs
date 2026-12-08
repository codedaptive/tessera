//! `Store::record_caught_up`: a sync's metadata, with no row changed, and the cleared copied-in mark, in one
//! transaction.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_metadata::delete_metadata;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::COPIED_IN_KEY;

impl Store {
    /// The single unmarked write a sync makes when no row changes: it sets each `metadata` key (the revision and the
    /// scope digest) stamped `updated_at`, sets no incomplete mark and leaves the write count as it is (server spec rule
    /// 56), and it ends a copy-in's catch-up (rule 55) by deleting the copied-in mark (`COPIED_IN_KEY`), all in one
    /// write transaction. `Store::revision` moves once; the content revision does not. A reader is
    /// `StoreError::ReadOnly`. On an overlay write handle (`LayeredStore::into_store`) it writes the overlay's own
    /// metadata only; the base is not touched.
    pub fn record_caught_up(
        &self,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<(), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.overlay.record_caught_up(metadata, updated_at);
        }
        self.write_transaction(|rows| {
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            delete_metadata(rows, COPIED_IN_KEY)
        })
    }
}
