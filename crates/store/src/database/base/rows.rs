//! `Store::rows`: the Kit's row interface on the current connection.

use std::sync::Arc;

use persistence_kit::RowStore;

use crate::store::database::base::store::Store;

impl Store {
    /// The row interface of the connection the store holds now. The lock is held only to clone the handle, so a
    /// caller keeps the connection open for as long as it keeps the handle.
    pub(in crate::store::database) fn rows(&self) -> Arc<dyn RowStore> {
        self.lock_connection().rows.clone()
    }
}
