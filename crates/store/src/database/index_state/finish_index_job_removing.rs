//! `Store::finish_index_job_removing`: a job's last rows, its metadata set and removed, its write count and the
//! cleared marks, in one transaction.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::record_finished_job::record_finished_job;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::check_removed_metadata::check_removed_metadata;
use crate::database::writes::delete_metadata::delete_metadata;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::database::writes::write_rows::write_rows;

impl Store {
    /// Write `batch` and `metadata` as `Store::write_batch_with_metadata` does, delete each key of `removed` (a key
    /// with no row is skipped), raise the write count by one and clear the incomplete and copied-in marks (server spec
    /// rules 46, 52, 55 and 56), all in one write transaction: all of it or, on an error, none of it. Returns the batch's report and
    /// the new count. Before anything is written, a reserved key in `removed` is `StoreError::ReservedMetadataKey`
    /// and a key both in `metadata` and in `removed` is `StoreError::MetadataSetAndRemoved`. A reader is
    /// `StoreError::ReadOnly`. On an overlay write handle (`LayeredStore::into_store`) it is
    /// `LayeredStore::finish_index_job_removing`: the overlay's rows, metadata, count and marks; the base never moves.
    pub fn finish_index_job_removing(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        removed: &[&str],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        check_removed_metadata(metadata, removed)?;
        if let Some(layer) = self.layer.as_deref() {
            return layer.finish_index_job_removing(batch, metadata, removed, updated_at);
        }
        self.write_transaction(|rows| {
            let report = write_rows(rows, batch)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            for key in removed {
                delete_metadata(rows, key)?;
            }
            Ok((report, record_finished_job(rows, updated_at)?))
        })
    }
}
