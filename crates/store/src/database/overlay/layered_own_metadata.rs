//! `LayeredStore::own_metadata`: the overlay's own metadata read.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// The overlay store's own value for `key`, `None` when the overlay has none, never the base's (unlike
    /// `SyncReads::metadata`, the merged read), once the pin is checked (`LayeredStore::require_current_pin`):
    /// a stale or unpinned overlay answers `StoreError::StaleLayer`.
    pub fn own_metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.require_current_pin()?;
        self.overlay.metadata(key)
    }
}
