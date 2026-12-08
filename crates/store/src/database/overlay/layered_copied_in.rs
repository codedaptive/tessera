//! `LayeredStore::copied_in`: whether the overlay's own copied-in mark is set.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// The top layer's own copied-in mark (`Store::copied_in` on the overlay store), never the base's, once the pin is
    /// checked (`LayeredStore::require_current_pin`): a stale or unpinned overlay answers `StoreError::StaleLayer`.
    pub fn copied_in(&self) -> Result<bool, StoreError> {
        self.require_current_pin()?;
        self.overlay.copied_in()
    }
}
