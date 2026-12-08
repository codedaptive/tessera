//! `LayeredStore::own_completion`: whether the overlay's own last job finished.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::IndexCompletion;

impl LayeredStore {
    /// The top layer's own completion (`Store::own_completion` on the overlay store), never folded with the base's
    /// (unlike `LayeredStore::completion`), once the pin is checked (`LayeredStore::require_current_pin`): a stale or
    /// unpinned overlay answers `StoreError::StaleLayer`.
    pub fn own_completion(&self) -> Result<IndexCompletion, StoreError> {
        self.require_current_pin()?;
        self.overlay.own_completion()
    }
}
