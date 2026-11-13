//! `MetadataWrites`: setting a value in the index's metadata.

use crate::database::base::store_error::StoreError;

/// The metadata write a writer makes. On a single layer it answers as the `Store` method of the same name.
pub trait MetadataWrites {
    fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError>;
}
