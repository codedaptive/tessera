//! `is_wal_database`: whether SQLite reports that an existing database is already in WAL mode.

use std::path::Path;
use std::time::Duration;

use crate::store::database::base::store_error::StoreError;
use crate::store::location::probe_wal;

/// Check WAL status through a read-only SQLite connection before constructing the Kit connection.
/// PersistenceKit sets WAL on every connection, which would change a rollback-mode or empty file.
/// SQLite-reported non-WAL, NOTADB or CORRUPT is false; an open or I/O failure is `StoreError::Unreadable`.
/// The caller's busy timeout bounds the lock wait; expired contention stays a retryable Kit error.
pub(in crate::store::database) fn is_wal_database(
    path: &Path,
    busy_timeout: Duration,
) -> Result<bool, StoreError> {
    probe_wal(path, busy_timeout)
}
