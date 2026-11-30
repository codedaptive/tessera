//! `Store::close`: close the index.

use std::sync::PoisonError;

use persistence_kit::Storage;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// Close the store. PersistenceKit's `close` buffers nothing and the connection closes when the store and every
    /// handle from `Store::storage` and `Store::rows` are dropped; this consumes the store, so dropping a store
    /// closes it just as well; this says so at the call site and reports the Kit's answer. Closing or dropping a
    /// writer waits for its background WAL heal if one was started. The worker uses the Kit's maintenance checkpoint phase and never runs VACUUM.
    /// On an overlay write handle (`LayeredStore::into_store`) the handle's own copy of the overlay's connection is
    /// dropped and the answer is the overlay store's `close`; the base is dropped with the layer.
    pub fn close(self) -> Result<(), StoreError> {
        let _ = self.wal_heal.join();
        if let Some(layer) = self.layer {
            drop(self.connection);
            return layer.overlay.close();
        }
        self.connection
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .storage
            .close()
            .map_err(StoreError::Kit)
    }
}
