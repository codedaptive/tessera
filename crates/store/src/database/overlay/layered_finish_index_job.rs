//! `LayeredStore::finish_index_job`: a job's last rows, the overlay's write count and its cleared mark, in one
//! overlay transaction.

use super::layered_store::LayeredStore;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::record_finished_job::record_finished_job;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::upsert_metadata::upsert_metadata;

impl LayeredStore {
    /// Write `batch` and `metadata` as `LayeredStore::write_batch_with_metadata` does, raise the overlay's write
    /// count by one and clear its incomplete mark, in one overlay write transaction: all of it or, on an error, none
    /// of it. Returns the batch's report and the overlay's new count. The layered form of `Store::finish_index_job`;
    /// the base is never written, so its count never moves. A read-only layer is `StoreError::ReadOnly`
    /// (`write_shadow`), and like the other writes it does not check the pin.
    pub fn finish_index_job(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        let shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| {
            let report = write_merged_rows(rows, &*self.base, &shadow, batch)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            Ok((report, record_finished_job(rows, updated_at)?))
        })
    }
}
