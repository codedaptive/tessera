//! `Store::require_writer`: refuse a write on a reader.

use super::store::Store;
use super::store_error::StoreError;

impl Store {
    /// `StoreError::ReadOnly` unless this store was opened with `open_writer`.
    pub(super) fn require_writer(&self) -> Result<(), StoreError> {
        if self.writable {
            Ok(())
        } else {
            Err(StoreError::ReadOnly)
        }
    }
}
