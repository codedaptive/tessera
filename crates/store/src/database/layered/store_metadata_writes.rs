//! `MetadataWrites for Store`: the metadata write on a single layer.

use super::metadata_writes::MetadataWrites;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// The method calls the inherent method of the same name.
impl MetadataWrites for Store {
    fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
        Store::set_metadata(self, key, value, updated_at)
    }
}
