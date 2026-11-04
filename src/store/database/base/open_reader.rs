//! `Store::open_reader`: open an existing index for reading only.

use std::path::Path;
use std::sync::Mutex;

use persistence_kit::Storage;

use crate::store::database::base::connection::Connection;
use crate::store::database::base::kit_storage::kit_storage;
use crate::store::database::base::reader_busy_timeout_secs::READER_BUSY_TIMEOUT_SECS;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::wal::wal_heal_thread::WalHealThread;
use crate::store::schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION};

impl Store {
    /// Open the index at `path` for reading. The reader writes no rows, schema or version.
    /// A reader starts no Kit WAL maintenance: only writer opens heal oversized WALs, as in the fork.
    /// - a missing file is `StoreError::NoIndex` (the Kit would create an empty one);
    /// - a file SQLite reports as NOTADB is `StoreError::SchemaVersion` with `found: 0`;
    /// - contention past the reader's busy timeout is a retryable `StoreError::Kit`;
    /// - invalid paths and WSL shared-index errors are preserved; other Kit constructor failures, including
    ///   corrupt files it refuses, are `StoreError::Unreadable`;
    /// - the Kit connection switches a rollback-mode or empty SQLite file to WAL (a known difference, S-49).
    ///   Without a store version it then reads as version 0; a rollback-mode store at this version opens.
    ///   SQLite may create WAL/shared-memory sidecars;
    /// - the Kit's `open` is not called, because it writes on every call and waits for the writer's lock
    ///   (design note, section 6). Without it the Kit decodes INTEGER as `Int` and TEXT as `Text`, which is every
    ///   store column;
    /// - the Kit reads the recorded version without DDL. A version other than `STORE_SCHEMA_VERSION` is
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
        let storage = kit_storage(path, READER_BUSY_TIMEOUT_SECS).map_err(|error| match error {
            error if error.is_not_a_database() => refused(0),
            error if error.is_busy() => error,
            StoreError::Kit(error) => StoreError::Unreadable {
                path: path.to_path_buf(),
                reason: error.to_string(),
            },
            error => error,
        })?;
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
