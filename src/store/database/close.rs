//! `Store::close`: close the index.

use std::sync::PoisonError;

use persistence_kit::Storage;

use super::store::Store;
use super::store_error::StoreError;

impl Store {
    /// Close the store. PersistenceKit's `close` buffers nothing and the connection closes when the store is
    /// dropped, which this consumes, so dropping a store closes it just as well; this says so at the call site and
    /// reports the Kit's answer.
    pub fn close(self) -> Result<(), StoreError> {
        self.connection
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .storage
            .close()
            .map_err(StoreError::Kit)
    }
}
