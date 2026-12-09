//! `LayeredStore::base_pin`: the base content revision the overlay is pinned to.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::search::read_counter::read_counter;
use crate::schema::BASE_CONTENT_REVISION_KEY;

impl LayeredStore {
    /// The base content revision stored under `BASE_CONTENT_REVISION_KEY` in the overlay, or `None` when the overlay
    /// has no pin (after `LayeredStore::clear_overlay_removing`). One primary-key read; a stored value that is not a
    /// decimal `u64` is an error (`read_counter`).
    pub fn base_pin(&self) -> Result<Option<u64>, StoreError> {
        read_counter(self.overlay.rows().as_ref(), BASE_CONTENT_REVISION_KEY)
    }
}
