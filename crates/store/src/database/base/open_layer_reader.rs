//! `Store::open_layer_reader`: the reader open, for an index or for an overlay's own file.

use std::path::Path;
use std::sync::{Arc, Mutex};

use persistence_kit::Storage;

use crate::database::base::connection::Connection;
use crate::database::base::kit_storage::kit_storage;
use crate::database::base::reader_busy_timeout_secs::READER_BUSY_TIMEOUT_SECS;
use crate::database::base::require_layer_kind::require_layer_kind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::wal::wal_heal_thread::WalHealThread;
use crate::schema::STORE_KIT_ID;
use crate::schema::STORE_SCHEMA_VERSION;

impl Store {
    /// Open the store file at `path` for reading. The reader writes no rows, schema or version.
    /// A reader starts no Kit WAL maintenance: only writer opens heal oversized WALs, as in the fork.
    /// - a path that is not a file at the initial check is `StoreError::NoIndex`; if the file is removed after
    ///   that check, the Kit may create an empty one;
    /// - a file SQLite reports as NOTADB is `StoreError::SchemaVersion` with `found: 0`;
    /// - contention past the reader's busy timeout is a retryable `StoreError::Kit`;
    /// - invalid paths and WSL shared-index errors are preserved; other Kit constructor failures, including
    ///   corrupt files it refuses, are `StoreError::Unreadable`;
    /// - the Kit connection switches a rollback-mode or empty SQLite file to WAL (a known difference from the fork).
    ///   Without a store version it then reads as version 0; a rollback-mode store at this version opens.
    ///   SQLite may create WAL/shared-memory sidecars;
    /// - the Kit's `open` is not called, because it writes on every call and waits for the writer's lock
    ///   (design note, section 6). Without it the Kit decodes INTEGER as `Int` and TEXT as `Text`, which is every
    ///   store column;
    /// - the Kit reads the recorded version without DDL. A version other than `STORE_SCHEMA_VERSION` is
    ///   `StoreError::SchemaVersion`: 0 when no store version could be read (not a Tessera index, or unreadable),
    ///   lower for one the builder has not migrated yet, higher for one a newer Tessera wrote;
    /// - then a file whose layer kind is not the one asked for is refused by `require_layer_kind`: `overlay: false`
    ///   refuses an overlay with `StoreError::OverlayNeedsBase`, `overlay: true` refuses anything else with
    ///   `StoreError::NotAnOverlay`.
    pub(in crate::database) fn open_layer_reader(path: &Path, overlay: bool) -> Result<Store, StoreError> {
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
        require_layer_kind(Some(storage.row_store().as_ref()), path, overlay)?;
        Ok(Store {
            connection: Mutex::new(Connection {
                rows: storage.row_store(),
                storage: Arc::new(storage),
            }),
            path: path.to_path_buf(),
            writable: false,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            busy_timeout_secs: READER_BUSY_TIMEOUT_SECS,
            wal_heal: WalHealThread::idle(),
            layer: None,
        })
    }
}
