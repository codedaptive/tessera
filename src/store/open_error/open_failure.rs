//! `open_failure`: the error to report for a failure while opening (the fork's `toDatabaseOpenError`).

use std::path::Path;

use super::connection_error::ConnectionError;
use super::database_open_error::DatabaseOpenError;
use super::sqlite_message::sqlite_message;
use crate::store::wsl::to_wsl_shared_index_error;

/// The error for `err`, raised while opening the database at `db_path`: the Windows/WSL guidance for an index the
/// two share, a `DatabaseOpenError` for any other failure SQLite reported (it carries a result code), and anything
/// else as it is.
///
/// rusqlite appends `: <path>` to SQLite's "unable to open database file"; that suffix is dropped, so the reason is
/// SQLite's text alone, as the fork reports it, and the path appears once.
pub(in crate::store) fn open_failure(err: rusqlite::Error, db_path: &Path) -> ConnectionError {
    if let Some(shared) = to_wsl_shared_index_error(&err, db_path, None) {
        return ConnectionError::WslSharedIndex(shared);
    }
    let rusqlite::Error::SqliteFailure(failure, _) = &err else {
        return ConnectionError::Sqlite(err);
    };
    let message = sqlite_message(&err);
    let path_suffix = format!(": {}", db_path.display());
    let reason = message.strip_suffix(&path_suffix).unwrap_or(&message);
    ConnectionError::Open(DatabaseOpenError::new(
        reason,
        failure.extended_code,
        db_path,
    ))
}
