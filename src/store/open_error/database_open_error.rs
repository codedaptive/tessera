//! `DatabaseOpenError`: opening the index failed in SQLite itself (the fork's `DatabaseOpenError` in
//! `src/db/open-error.ts`).

use std::fmt;
use std::path::PathBuf;

use super::open_hint::open_hint;

/// A failure SQLite reported while opening the database at `db_path`, in the connection itself or in the open's
/// first statements (a locked, damaged or foreign file, an I/O error). The message names what SQLite said, its code
/// and the path, with a short hint at the usual cause:
///
/// `Could not open the CodeGraph database at <path>: <reason> (<SQLITE_CODE>). <hint>`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseOpenError {
    /// The database that would not open.
    pub db_path: PathBuf,
    /// SQLite's message, such as "unable to open database file".
    pub reason: String,
    /// SQLite's extended result code.
    pub extended_code: i32,
    /// SQLite's name for the primary result code, such as `SQLITE_CANTOPEN`.
    pub sqlite_code: String,
}

impl fmt::Display for DatabaseOpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Could not open the CodeGraph database at {}: {} ({}).",
            self.db_path.display(),
            self.reason,
            self.sqlite_code
        )?;
        match open_hint(&self.sqlite_code) {
            Some(hint) => write!(f, " {hint}"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for DatabaseOpenError {}
