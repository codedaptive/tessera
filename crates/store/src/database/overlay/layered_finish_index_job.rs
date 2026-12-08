//! `LayeredStore::finish_index_job`: a job's last rows, the overlay's write count and its cleared marks, in one
//! overlay transaction.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;

impl LayeredStore {
    /// `LayeredStore::finish_index_job_removing` with nothing removed: write `batch` and `metadata` as
    /// `LayeredStore::write_batch_with_metadata` does, raise the overlay's write count by one and clear its incomplete
    /// and copied-in marks, in one overlay write transaction: all of it or, on an error, none of it. Returns the batch's report and
    /// the overlay's new count. The layered form of `Store::finish_index_job`; the base is never written, so its count
    /// never moves. A read-only layer is `StoreError::ReadOnly` (`write_shadow`), and like the other writes it does
    /// not check the pin.
    pub fn finish_index_job(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        self.finish_index_job_removing(batch, metadata, &[], updated_at)
    }
}
