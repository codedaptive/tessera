//! `Store::write_batch_with_metadata`: write a batch's rows and set metadata values in one transaction.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::database::writes::write_rows::write_rows;

impl Store {
    /// Write `batch` as `Store::write_batch` does and set each (key, value) of `metadata` as `Store::set_metadata`
    /// does, stamped `updated_at`, in one write transaction: all of it or, on an error, none of it. A reader is
    /// `StoreError::ReadOnly`. Like `write_batch`, `Store::revision` moves once per call; the content revision moves
    /// only when the batch changes index content (metadata is not content, so an empty batch moves only the
    /// revision). For a sync that records the revision it landed beside the rows that land it (server spec rule 11).
    /// On an overlay write handle (`LayeredStore::into_store`) the rows and metadata go to the overlay only, in one
    /// overlay transaction (`LayeredStore::write_batch_with_metadata`).
    pub fn write_batch_with_metadata(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<BatchReport, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.write_batch_with_metadata(batch, metadata, updated_at);
        }
        self.write_transaction(|rows| {
            let report = write_rows(rows, batch)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            Ok(report)
        })
    }
}
