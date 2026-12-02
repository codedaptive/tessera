//! `LayeredStore::begin_index_job`: set the incomplete mark in the overlay.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// Set the overlay's own incomplete mark as `Store::begin_index_job` does; the base is not touched. A read-only
    /// layer is `StoreError::ReadOnly`, and like the other writes it does not check the pin.
    pub fn begin_index_job(&self, updated_at: i64) -> Result<(), StoreError> {
        self.overlay.begin_index_job(updated_at)
    }
}
