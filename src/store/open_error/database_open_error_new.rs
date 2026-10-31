//! `DatabaseOpenError::new`: the error for one SQLite failure.

use std::path::Path;

use super::database_open_error::DatabaseOpenError;
use super::sqlite_code_name::sqlite_code_name;

impl DatabaseOpenError {
    /// The error for SQLite's `reason` and `extended_code`, raised opening `db_path`. The code's name comes from its
    /// low byte, the primary code.
    pub fn new(reason: &str, extended_code: i32, db_path: &Path) -> DatabaseOpenError {
        DatabaseOpenError {
            db_path: db_path.to_path_buf(),
            reason: reason.to_string(),
            extended_code,
            sqlite_code: sqlite_code_name(extended_code),
        }
    }
}
