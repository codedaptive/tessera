//! `Store::require_writer`: refuse a write on a reader.

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;

impl Store {
    /// `StoreError::ReadOnly` unless this store was opened with `open_writer`.
    pub(in crate::store::database) fn require_writer(&self) -> Result<(), StoreError> {
        if self.writable {
            Ok(())
        } else {
            Err(StoreError::ReadOnly)
        }
    }
}
