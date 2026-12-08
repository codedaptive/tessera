//! `Store::set_metadata`: set one project metadata value.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::database::layered::MetadataWrites;

impl Store {
    /// Set `key` to `value`, stamped `updated_at` (milliseconds since the epoch, the caller's clock), replacing any
    /// earlier value (the fork's `setMetadata`). It is its own commit and moves neither revision; to set metadata in
    /// the same transaction as a batch's rows, use `Store::write_batch_with_metadata`.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base, and refuses `BASE_CONTENT_REVISION_KEY` with
    /// `StoreError::PinBySetMetadata` (`MetadataWrites for LayeredStore`); a store with no layer writes that key.
    pub fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return MetadataWrites::set_metadata(layer, key, value, updated_at);
        }
        self.require_writer()?;
        upsert_metadata(self.rows().as_ref(), key, value, updated_at)
    }
}
