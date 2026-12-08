//! `Store::mark_copied_in`: set the copied-in mark a copy-in leaves until its catch-up finishes.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::COPIED_IN_KEY;

impl Store {
    /// Set the copied-in mark (`COPIED_IN_KEY`) to `updated_at` (milliseconds since the epoch, the caller's clock): a
    /// copy-in keeps the sibling's state until its catch-up finishes (server spec rule 55). `Store::finish_index_job`,
    /// `Store::finish_index_job_removing` and `Store::record_caught_up` clear it. Its own commit, like
    /// `Store::set_metadata`: it moves neither `Store::revision` nor the content revision. A reader is
    /// `StoreError::ReadOnly`. On an overlay write handle (`LayeredStore::into_store`) it marks the overlay's own file
    /// only; the base is not touched.
    pub fn mark_copied_in(&self, updated_at: i64) -> Result<(), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.overlay.mark_copied_in(updated_at);
        }
        self.require_writer()?;
        upsert_metadata(
            self.rows().as_ref(),
            COPIED_IN_KEY,
            &updated_at.to_string(),
            updated_at,
        )
    }
}
