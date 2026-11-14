//! `MetadataWrites for LayeredStore`: the metadata write over a stack.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::MetadataWrites;

/// Metadata is each layer's own: the value goes into the overlay's metadata, and the base's is not touched.
impl MetadataWrites for LayeredStore {
    fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
        self.overlay.set_metadata(key, value, updated_at)
    }
}
