//! `LayeredStore::write_batch_pinned`: a batch's rows and the overlay's pin in one transaction.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::now_millis::now_millis;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::schema::BASE_CONTENT_REVISION_KEY;

impl LayeredStore {
    /// Write `batch` into the overlay and pin it to the base content `revision`, in one overlay write transaction
    /// (`LayeredStore::write_batch_with_metadata`): the rows and the pin land together or, on an error, neither does,
    /// so the overlay never claims a revision whose rows it lacks (server spec rule 11). The pin is the one
    /// `LayeredStore::pin_base` sets.
    pub fn write_batch_pinned(&self, batch: &StoreBatch, revision: u64) -> Result<BatchReport, StoreError> {
        self.write_batch_with_metadata(batch, &[(BASE_CONTENT_REVISION_KEY, &revision.to_string())], now_millis())
    }
}
