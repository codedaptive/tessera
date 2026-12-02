//! `Store::begin_index_job`: set the incomplete mark a job's first write carries.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::INDEX_INCOMPLETE_KEY;

impl Store {
    /// Set the incomplete mark (`INDEX_INCOMPLETE_KEY`) to `updated_at` (milliseconds since the epoch, the caller's
    /// clock), so a job cut short from here on leaves it set (server spec rule 56) and `Store::completion` answers
    /// `IndexCompletion::Incomplete` until `Store::finish_index_job` clears it. Its own commit, like
    /// `Store::set_metadata`: it moves neither `Store::revision` nor the content revision. A reader is
    /// `StoreError::ReadOnly`. On an overlay write handle (`LayeredStore::into_store`) it marks the overlay only
    /// (`LayeredStore::begin_index_job`).
    pub fn begin_index_job(&self, updated_at: i64) -> Result<(), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.begin_index_job(updated_at);
        }
        self.require_writer()?;
        upsert_metadata(
            self.rows().as_ref(),
            INDEX_INCOMPLETE_KEY,
            &updated_at.to_string(),
            updated_at,
        )
    }
}
