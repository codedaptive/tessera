//! `Store::reconnect`: replace the writer's connection with a fresh one.

use std::sync::atomic::Ordering;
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
    /// lock. The store calls it after a failed `COMMIT`
    /// (`Store::write_transaction`), so the next write starts on a fresh connection.
    ///
    /// The old connection closes only when every handle from `Store::storage` and `Store::rows` is dropped, so the
    /// caller drops its own first. The Kit's `open` runs on the new connection after the old one is gone: it writes, and
    /// would otherwise wait for the lock an open transaction on the old connection holds.
    pub(in crate::database) fn reconnect(&self) -> Result<(), StoreError> {
        // Memo ownership follows this Store's current connection, never a replacement.
        let drop_memos = || {
            *self
                .dominant_file_memo
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            *self
                .name_substring_memo
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
        };
        drop_memos();
        let storage = kit_storage(&self.path, self.busy_timeout_secs)?;
        let fresh = Connection {
            rows: storage.row_store(),
            storage: Arc::new(storage),
        };
        let stale = std::mem::replace(&mut *self.lock_connection(), fresh);
        drop(stale);
        // The generation moves only once the new connection is in place, and the memos clear again after it: a read
        // that loaded the old generation either sees the new one and inserts nothing, or inserted before this clear
        // drops it; a read that loads the new generation reads through the new connection.
        self.memo_generation.fetch_add(1, Ordering::SeqCst);
        drop_memos();
        self.lock_connection()
            .storage
            .open(&store_schema())
            .map_err(|err| kit_error(err, &self.path))
    }
}
