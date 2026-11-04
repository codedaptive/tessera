//! `Store::open_reader`: open an existing index for reading only.

use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use persistence_kit::Storage;

use crate::store::database::base::connection::Connection;
use crate::store::database::base::is_wal_database::is_wal_database;
use crate::store::database::base::kit_storage::kit_storage;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::wal::wal_heal_thread::WalHealThread;
use crate::store::schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION};

/// How long the read-only WAL check and the Kit connection each wait for SQLite's lock. A reader takes no
/// write lock (it never calls the Kit's `open`), so these waits cover SQLite's brief locks, such as WAL recovery.
const READER_BUSY_TIMEOUT_SECS: f64 = 5.0;

impl Store {
    /// Open the index at `path` for reading. The reader writes nothing to the main database file:
    /// SQLite may create its own WAL/shared-memory sidecars for a WAL-format file, even a damaged one.
    /// A reader starts no Kit WAL maintenance: only writer opens heal oversized WALs, as in the fork.
    /// - a missing file is `StoreError::NoIndex` (the Kit would create an empty one);
    /// - an open or I/O failure in the read-only WAL check is `StoreError::Unreadable`;
    /// - contention past the reader's busy timeout is a retryable `StoreError::Kit`;
    /// - a file SQLite reports as non-WAL, NOTADB or CORRUPT is `StoreError::SchemaVersion` with `found: 0`,
    ///   refused by a read-only SQLite check before constructing the Kit connection (which would switch it to
    ///   WAL). Every store file is in WAL;
    /// - the Kit's `open` is not called, because it writes on every call and waits for the writer's lock
    ///   (design note, section 6). Without it the Kit decodes INTEGER as `Int` and TEXT as `Text`, which is every
    ///   store column;
    /// - the recorded version is read with a plain query. A version other than `STORE_SCHEMA_VERSION` is
    ///   `StoreError::SchemaVersion`: 0 when no store version could be read (not a Tessera index, or unreadable),
    ///   lower for one the builder has not migrated yet, higher for one a newer Tessera wrote.
    pub fn open_reader(path: &Path) -> Result<Store, StoreError> {
        if !path.is_file() {
            return Err(StoreError::NoIndex {
                path: path.to_path_buf(),
            });
        }
        let refused = |found| StoreError::SchemaVersion {
            found,
            expected: STORE_SCHEMA_VERSION,
        };
        if !is_wal_database(path, Duration::from_secs_f64(READER_BUSY_TIMEOUT_SECS))? {
            return Err(refused(0));
        }
        let storage = kit_storage(path, READER_BUSY_TIMEOUT_SECS)?;
        let found = storage
            .current_schema_version_for(STORE_KIT_ID)
            .map_err(StoreError::Kit)?;
        if found != STORE_SCHEMA_VERSION {
            return Err(refused(found));
        }
        Ok(Store {
            connection: Mutex::new(Connection {
                rows: storage.row_store(),
                storage,
            }),
            path: path.to_path_buf(),
            writable: false,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            busy_timeout_secs: READER_BUSY_TIMEOUT_SECS,
            wal_heal: WalHealThread::idle(),
        })
    }
}
