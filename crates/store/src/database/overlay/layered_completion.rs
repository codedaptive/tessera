//! `LayeredStore::completion`: whether the overlay's last job finished.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::IndexCompletion;

impl LayeredStore {
    /// The overlay store's own completion (`Store::completion`), never the base's, once the pin is checked
    /// (`LayeredStore::require_current_pin`): a stale or unpinned overlay answers `StoreError::StaleLayer`.
    pub fn completion(&self) -> Result<IndexCompletion, StoreError> {
        self.require_current_pin()?;
        self.overlay.completion()
    }
}
