//! `is_wal_database`: whether SQLite reports that an existing database is already in WAL mode.

use std::path::Path;

use crate::store::database::base::store_error::StoreError;
use crate::store::location::probe_wal;

/// Check WAL status through a read-only SQLite connection before constructing the Kit connection.
/// PersistenceKit sets WAL on every connection, which would change a rollback-mode or empty file.
/// SQLite-reported non-WAL, NOTADB or CORRUPT is false; an open or I/O failure is `StoreError::Unreadable`.
pub(in crate::store::database) fn is_wal_database(path: &Path) -> Result<bool, StoreError> {
    probe_wal(path)
}
