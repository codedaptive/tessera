//! `Store::lock_connection`: the store's connection, locked.

use std::sync::{MutexGuard, PoisonError};

use super::connection::Connection;
use super::store::Store;

impl Store {
    /// The connection, locked for as long as the guard lives. The guarded value is only cloned from, swapped
    /// whole, or called into (the Kit keeps its own state consistent), so a panic while it was held leaves no
    /// half-written `Connection`, and a poisoned lock is taken as it is.
    pub(super) fn lock_connection(&self) -> MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
