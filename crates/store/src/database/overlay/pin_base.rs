//! `LayeredStore::pin_base`: record the base content revision the overlay now matches.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::now_millis::now_millis;
use crate::schema::BASE_CONTENT_REVISION_KEY;

impl LayeredStore {
    /// Set the overlay's pin to `revision`, replacing any earlier one. A sync calls it once the overlay has been
    /// rebuilt over the base at that content revision; reads answer again while the base stays there. Like
    /// `Store::set_metadata`, it moves neither of the overlay's revisions. It is its own commit; to set the pin in the
    /// same transaction as the rows that land that revision, use `LayeredStore::write_batch_pinned`.
    pub fn pin_base(&self, revision: u64) -> Result<(), StoreError> {
        self.overlay
            .set_metadata(BASE_CONTENT_REVISION_KEY, &revision.to_string(), now_millis())
    }
}
