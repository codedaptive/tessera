//! `Store::storage`: the Kit's storage on the current connection.

use std::sync::Arc;

use persistence_kit::SqliteStorage;

use crate::database::base::store::Store;

impl Store {
    /// The storage of the connection the store holds now, which runs its transactions (`in_transaction`). The lock
    /// is held only to clone the handle, so a caller keeps the connection open for as long as it keeps the handle.
    pub(in crate::database) fn storage(&self) -> Arc<SqliteStorage> {
        self.lock_connection().storage.clone()
    }
}
