//! `LayeredStore::write_batch_with_metadata`: a batch's rows and metadata values into the overlay in one transaction.

use super::layered_store::LayeredStore;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::store_error::StoreError;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::upsert_metadata::upsert_metadata;

impl LayeredStore {
    /// Write `batch` as `FileWrites::write_batch` does on this stack (`write_merged_rows`) and set each (key, value)
    /// of `metadata` in the overlay's own metadata, stamped `updated_at`, in one overlay write transaction: all of it
    /// or, on an error, none of it. The layered form of `Store::write_batch_with_metadata`; the base is never
    /// written. A read-only layer is `StoreError::ReadOnly` (`write_shadow`), and like the other writes it does not
    /// check the pin.
    pub fn write_batch_with_metadata(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<BatchReport, StoreError> {
        let shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| {
            let report = write_merged_rows(rows, &*self.base, &shadow, batch)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            Ok(report)
        })
    }
}
