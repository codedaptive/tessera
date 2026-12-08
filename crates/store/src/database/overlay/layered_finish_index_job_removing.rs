//! `LayeredStore::finish_index_job_removing`: a job's last rows, the overlay's metadata set and removed, its write
//! count and its cleared marks, in one overlay transaction.

use super::layered_store::LayeredStore;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::record_finished_job::record_finished_job;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::check_removed_metadata::check_removed_metadata;
use crate::database::writes::delete_metadata::delete_metadata;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::upsert_metadata::upsert_metadata;

impl LayeredStore {
    /// Write `batch` and `metadata` as `LayeredStore::write_batch_with_metadata` does, delete each key of `removed`
    /// from the overlay, raise the overlay's write count by one and clear its incomplete and copied-in marks (server spec
    /// rules 55 and 56), in one overlay write
    /// transaction: all of it or, on an error, none of it. Returns the batch's report and the overlay's new count.
    /// Only overlay rows are deleted, never the base's: a removed key's `own_metadata` is then `None` and the merged
    /// read answers from the next layer down that holds it, else the base (server spec rule 11: the sync writes only
    /// to the overlay). The checks of `Store::finish_index_job_removing` come first. A read-only layer is
    /// `StoreError::ReadOnly` (`write_shadow`), and like the other writes it does not check the pin.
    pub fn finish_index_job_removing(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        removed: &[&str],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        check_removed_metadata(metadata, removed)?;
        let shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| {
            let report = write_merged_rows(rows, &*self.base, &shadow, batch)?;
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
