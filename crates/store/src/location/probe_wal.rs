//! `probe_wal`: the narrowly authorized read-only SQLite WAL-status adapter (S-19).

use std::path::Path;
use std::time::Duration;

use persistence_kit::StorageError;
use rusqlite::{Connection, ErrorCode, OpenFlags};

use crate::store::StoreError;

/// Ask SQLite whether the existing database is already in WAL mode, without assigning journal mode.
/// SQLite manages its own descriptors: closing an independent header descriptor could release a live
/// connection's POSIX locks. PersistenceKit's constructor cannot do this check because it sets WAL.
/// The local READ_ONLY connection is dropped on every return path; it cannot create a missing database.
/// SQLite may create its own WAL/shared-memory sidecars beside a WAL-format file, even a damaged one;
/// the main database's bytes and mtime remain unchanged.
pub(in crate::store) fn probe_wal(path: &Path, busy_timeout: Duration) -> Result<bool, StoreError> {
    let inspect = || -> rusqlite::Result<String> {
        let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        // Honor the caller's lock-wait budget during the read-only WAL check.
        connection.busy_timeout(busy_timeout)?;
        #[cfg(test)]
        super::probe_wal_tests::record_busy_timeout(busy_timeout);
        connection.query_row("PRAGMA journal_mode", [], |row| row.get(0))
    };
    match inspect() {
        Ok(mode) => Ok(mode.eq_ignore_ascii_case("wal")),
        Err(error)
            if matches!(
                error.sqlite_error_code(),
                Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)
            ) =>
        {
            Ok(false)
        }
        Err(error)
            if matches!(
                error.sqlite_error_code(),
                Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
            ) =>
        {
            // Contention remains a retryable Kit error, not evidence of an unreadable file.
            Err(StoreError::Kit(StorageError::BackendError {
                underlying: error.to_string(),
            }))
        }
        Err(error) => Err(StoreError::Unreadable {
            path: path.to_path_buf(),
            reason: error.to_string(),
        }),
    }
}
