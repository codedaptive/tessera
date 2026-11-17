//! `Store::reconnect`: replace the writer's connection with a fresh one.

use std::sync::Arc;

use persistence_kit::Storage;

use crate::database::base::connection::Connection;
use crate::database::base::kit_error::kit_error;
use crate::database::base::kit_storage::kit_storage;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::schema::store_schema;

impl Store {
    /// Open a new connection to the file, with the same busy timeout, put it in place of the current one and close
    /// the current one. Closing a SQLite connection rolls back any transaction still open on it and frees the write
    /// lock. This is how the store gets out of a transaction PersistenceKit v1.1.0 left open after a failed `COMMIT`
    /// (issue 4 in `docs/MOOT-KIT-ISSUES.md`): that Kit's own rollback does nothing once its depth is 0.
    ///
    /// The old connection closes only when every handle from `Store::storage` and `Store::rows` is dropped, so the
    /// caller drops its own first. The Kit's `open` runs on the new connection after the old one is gone: it writes, and
    /// would otherwise wait for the lock an open transaction on the old connection holds.
    pub(in crate::database) fn reconnect(&self) -> Result<(), StoreError> {
        // S-16: memo ownership follows this Store's current connection, never a replacement.
        *self
            .dominant_file_memo
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        *self
            .name_substring_memo
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        let storage = kit_storage(&self.path, self.busy_timeout_secs)?;
        let fresh = Connection {
            rows: storage.row_store(),
            storage: Arc::new(storage),
        };
        let stale = std::mem::replace(&mut *self.lock_connection(), fresh);
        drop(stale);
        self.lock_connection()
            .storage
            .open(&store_schema())
            .map_err(|err| kit_error(err, &self.path))
    }
}
