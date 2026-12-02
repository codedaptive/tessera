//! `LayeredStore::write_count`: the overlay's own write count.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// The overlay store's own write count (`Store::write_count`), never the base's, once the pin is checked
    /// (`LayeredStore::require_current_pin`): a stale or unpinned overlay answers `StoreError::StaleLayer`.
    pub fn write_count(&self) -> Result<u64, StoreError> {
        self.require_current_pin()?;
        self.overlay.write_count()
    }
}
