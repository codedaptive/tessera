//! `Store::write_count`: how many index jobs have finished on this index.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search::read_counter::read_counter;
use crate::schema::WRITE_COUNT_KEY;

impl Store {
    /// The write count `Store::finish_index_job` raises (server spec rule 52): 0 on an index no job has finished on,
    /// including one made before the count existed. An unreadable count is an error (`read_counter`). On an overlay
    /// write handle (`LayeredStore::into_store`) it answers the overlay's own count while its pin is current
    /// (`LayeredStore::write_count`).
    pub fn write_count(&self) -> Result<u64, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.write_count();
        }
        Ok(read_counter(self.rows().as_ref(), WRITE_COUNT_KEY)?.unwrap_or(0))
    }
}
