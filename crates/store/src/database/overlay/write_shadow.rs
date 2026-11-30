//! `LayeredStore::write_shadow`: what the overlay hides in its base, as a write reads it.

use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// The `ShadowedReads` a write decides by: the cached set while the pin is current (`shadowed_reads`), and one
    /// built afresh when it is stale (`unpinned_shadow`), since writes never check the pin. A reader is refused first
    /// (`StoreError::ReadOnly`), before any base read, so a write on `LayeredStore::open_reader` is `ReadOnly` whatever
    /// the base answers. A base that is itself a stale overlay still refuses the base reads the set needs.
    pub(in crate::database) fn write_shadow(&self) -> Result<Arc<ShadowedReads>, StoreError> {
        self.overlay.require_writer()?;
        match self.shadowed_reads() {
            Err(StoreError::StaleLayer { .. }) => Ok(Arc::new(self.unpinned_shadow()?)),
            current => current,
        }
    }
}
