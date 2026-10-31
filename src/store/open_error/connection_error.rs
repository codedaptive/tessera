//! `ConnectionError`: why opening, using or closing the index database failed.

use std::fmt;
use std::path::PathBuf;

use super::database_open_error::DatabaseOpenError;
use crate::store::wsl::WslSharedIndexError;

/// A failure of the database connection. Opening reports `NotFound`, `Io`, `Open` or `WslSharedIndex`, as the fork's
/// `DatabaseConnection.open` and `initialize` throw them; a call on an open connection reports `WslSharedIndex` or
/// `Sqlite`.
#[derive(Debug)]
pub enum ConnectionError {
    /// An open of an existing database found no file. Its message is the fork's: `Database not found: <path>`.
    NotFound {
        /// The path that was opened.
        db_path: PathBuf,
    },
    /// The database's folder could not be created.
    Io {
        /// The folder.
        path: PathBuf,
        /// What the file system said.
        source: std::io::Error,
    },
    /// SQLite could not open the database.
    Open(DatabaseOpenError),
    /// A SQLite I/O error on an index that Windows and WSL most likely share.
    WslSharedIndex(WslSharedIndexError),
    /// Any other failure: on an open connection, or one rusqlite raised rather than SQLite.
    Sqlite(rusqlite::Error),
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectionError::NotFound { db_path } => {
                write!(f, "Database not found: {}", db_path.display())
            }
            ConnectionError::Io { path, source } => {
                write!(f, "Could not create {}: {source}", path.display())
            }
            ConnectionError::Open(err) => err.fmt(f),
            ConnectionError::WslSharedIndex(err) => err.fmt(f),
            ConnectionError::Sqlite(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for ConnectionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConnectionError::NotFound { .. } => None,
            ConnectionError::Io { source, .. } => Some(source),
            ConnectionError::Open(err) => Some(err),
            ConnectionError::WslSharedIndex(err) => Some(err),
            ConnectionError::Sqlite(err) => Some(err),
        }
    }
}
