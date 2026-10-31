//! `call_failure`: the error to report for a failed call on an open connection.

use std::path::Path;

use super::connection_error::ConnectionError;
use crate::store::wsl::to_wsl_shared_index_error;

/// The error for `err`, raised by a call on the open database at `db_path`: the Windows/WSL guidance for an index
/// the two share, else `err` as it is. The fork's SQLite adapter rewrites every failed call this way, because a
/// shared index can start failing at any query, not only at open.
pub(in crate::store) fn call_failure(err: rusqlite::Error, db_path: &Path) -> ConnectionError {
    match to_wsl_shared_index_error(&err, db_path, None) {
        Some(shared) => ConnectionError::WslSharedIndex(shared),
        None => ConnectionError::Sqlite(err),
    }
}
