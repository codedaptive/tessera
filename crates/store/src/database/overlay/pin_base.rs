//! `LayeredStore::pin_base`: record the base content revision the overlay now matches.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::now_millis::now_millis;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::BASE_CONTENT_REVISION_KEY;

impl LayeredStore {
    /// Set the overlay's pin to `revision`, replacing any earlier one, in its own overlay write transaction. It is for
    /// an overlay whose rows already match the base at that content revision (a sync pins with its rows, through
    /// `write_batch_with_metadata`); reads answer again while the base stays there. The commit moves the overlay's
    /// revision (`Store::revision`), so a `read_one_state` it lands in reads again (server spec rule 54), but not its content revision, so an overlay above this one stays
    /// current. A read-only overlay is `StoreError::ReadOnly`. To set the pin in the same transaction as the rows that
    /// land that revision, use `LayeredStore::write_batch_pinned`.
    pub fn pin_base(&self, revision: u64) -> Result<(), StoreError> {
        let value = revision.to_string();
        self.overlay
            .write_transaction(|rows| upsert_metadata(rows, BASE_CONTENT_REVISION_KEY, &value, now_millis()))
    }
}
