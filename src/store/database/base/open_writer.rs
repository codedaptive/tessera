//! `Store::open_writer`: open or create the index as the one writer.

use std::path::Path;
use std::sync::Mutex;

use persistence_kit::Storage;

use crate::store::database::base::connection::Connection;
use crate::store::database::base::kit_error::kit_error;
use crate::store::database::base::kit_storage::kit_storage;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::schema::{store_schema, STORE_KIT_ID, STORE_SCHEMA_VERSION};

/// How long the writer waits for SQLite's lock. Only another writer holds it for long, and the builder is the only
/// writer, so a long wait is a stuck process, not contention.
pub(in crate::store::database) const WRITER_BUSY_TIMEOUT_SECS: f64 = 30.0;

impl Store {
    /// Open the index at `path` for writing, creating the file and its folder when missing. A file recorded at a
    /// version above `STORE_SCHEMA_VERSION` (a newer Tessera wrote it) is refused with `StoreError::SchemaVersion`
    /// before PersistenceKit's `open` runs, so this version's tables are never written into it. Otherwise the Kit's
    /// `open` creates the store's tables and indexes, replays any pending migrations and records the version.
    pub fn open_writer(path: &Path) -> Result<Store, StoreError> {
        let storage = kit_storage(path, WRITER_BUSY_TIMEOUT_SECS)?;
        let version = || {
            storage
                .current_schema_version_for(STORE_KIT_ID)
                .map_err(StoreError::Kit)
        };
        let recorded = version()?;
        if recorded > STORE_SCHEMA_VERSION {
            return Err(StoreError::SchemaVersion {
                found: recorded,
                expected: STORE_SCHEMA_VERSION,
            });
        }
        storage
            .open(&store_schema())
            .map_err(|err| kit_error(err, path))?;
        let found = version()?;
        if found != STORE_SCHEMA_VERSION {
            return Err(StoreError::SchemaVersion {
                found,
                expected: STORE_SCHEMA_VERSION,
            });
        }
        Ok(Store {
            connection: Mutex::new(Connection {
                rows: storage.row_store(),
                storage,
            }),
            path: path.to_path_buf(),
            writable: true,
        })
    }
}
