//! `LayeredStore::require_current_pin`: refuse a read of an overlay built over another base revision.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::LayerId;

impl LayeredStore {
    /// `Ok` when the overlay's pin equals the base's current content revision; otherwise
    /// `StoreError::StaleLayer` naming this layer, with the pin (`None` when there is none) and the base's revision.
    /// A base that is itself a stale overlay fails here with its own error, naming itself. Every read runs it first
    /// (a stack never answers from mixed revisions); writes do not.
    pub(in crate::database) fn require_current_pin(&self) -> Result<(), StoreError> {
        let pinned = self.base_pin()?;
        let base = self.base.content_revision()?;
        if pinned == Some(base) {
            Ok(())
        } else {
            Err(StoreError::StaleLayer { layer: LayerId::new(self.overlay.path()), pinned, base })
        }
    }
}
