//! `Store::finish_index_job`: a job's last rows, its write count and the cleared marks, in one transaction.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;

impl Store {
    /// `Store::finish_index_job_removing` with nothing removed: write `batch` and `metadata` as
    /// `Store::write_batch_with_metadata` does, raise the write count by one and clear the incomplete and copied-in marks
    /// (server spec rules 52, 55 and 56), all in one write transaction: all of it or, on an error, none of it, so a failed finish
    /// leaves the count and the marks as they were. Returns the batch's report and the new count. An empty batch
    /// (`StoreBatch::default()`) with no metadata is the plain finish. A reader is `StoreError::ReadOnly`. It is a
    /// write transaction, so `Store::revision` moves once; the content revision moves only when the batch changes
    /// index content. On an overlay write handle (`LayeredStore::into_store`) the rows, count and marks are the
    /// overlay's (`LayeredStore::finish_index_job`); the base's count never moves.
    pub fn finish_index_job(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        self.finish_index_job_removing(batch, metadata, &[], updated_at)
    }
}
