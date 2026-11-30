//! `Store::lock_connection`: the store's connection, locked.

use std::sync::{MutexGuard, PoisonError};

use crate::database::base::connection::Connection;
use crate::database::base::store::Store;

impl Store {
    /// The connection, locked for as long as the guard lives. The guarded value is only cloned from, swapped
    /// whole, or called into (the Kit keeps its own state consistent), so a panic while it was held leaves no
    /// half-written `Connection`, and a poisoned lock is taken as it is. On an overlay write handle
    /// (`LayeredStore::into_store`) it is the overlay store's connection, so `Store::storage`, `Store::rows`,
    /// `Store::reconnect` and the WAL calls on the handle reach the overlay's live connection, never the copy of
    /// its handles the write handle was made with.
    pub(in crate::database) fn lock_connection(&self) -> MutexGuard<'_, Connection> {
        match &self.layer {
            Some(layer) => layer.overlay.lock_connection(),
            None => self
                .connection
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        }
    }
}
