//! `MetadataWrites for LayeredStore`: the metadata write over a stack.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::MetadataWrites;
use crate::schema::BASE_CONTENT_REVISION_KEY;

/// Metadata is each layer's own: the value goes into the overlay's metadata, and the base's is not touched. The pin
/// key, `BASE_CONTENT_REVISION_KEY`, is refused with `StoreError::PinBySetMetadata`: `LayeredStore::create`,
/// `write_batch_pinned` and `write_batch_with_metadata` set it in a write transaction, which moves the overlay's
/// revision that `read_one_state` compares.
impl MetadataWrites for LayeredStore {
    fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
        if key == BASE_CONTENT_REVISION_KEY {
            return Err(StoreError::PinBySetMetadata);
        }
        self.overlay.set_metadata(key, value, updated_at)
    }
}
