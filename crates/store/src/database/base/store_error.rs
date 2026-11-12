//! `StoreError`: why a store call failed.

use std::fmt;
use std::path::PathBuf;

use ::shared::PROGRAM_NAME;
use persistence_kit::StorageError;

use crate::row::RowError;
use crate::wsl::WslSharedIndexError;

/// A failed store call.
#[derive(Debug)]
pub enum StoreError {
    /// PersistenceKit or SQLite failed.
    Kit(StorageError),
    /// A row could not be converted to or from a shared type.
    Row(RowError),
    /// A SQLite I/O error on an index that Windows and WSL most likely share.
    Wsl(WslSharedIndexError),
    /// A reader was asked to open a file that does not exist. A reader never creates one.
    NoIndex {
        /// The path asked for.
        path: PathBuf,
    },
    /// The path is not valid UTF-8, which PersistenceKit's configuration requires.
    InvalidPath {
        /// The path asked for.
        path: PathBuf,
    },
    /// The index could not be read or decoded.
    Unreadable {
        /// The path asked for.
        path: PathBuf,
        /// The underlying failure's message.
        reason: String,
    },
    /// The file's recorded format version is not the one this Tessera reads (0: no store version could be read:
    /// not a Tessera index, or unreadable).
    SchemaVersion {
        /// The version recorded in the file.
        found: i32,
        /// `STORE_SCHEMA_VERSION`.
        expected: i32,
    },
    /// A write was asked of a store opened for reading.
    ReadOnly,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Kit(err) => write!(f, "index database: {err}"),
            StoreError::Row(err) => write!(f, "index row: {err}"),
            StoreError::Wsl(err) => write!(f, "{err}"),
            StoreError::NoIndex { path } => write!(f, "no index at {}", path.display()),
            StoreError::InvalidPath { path } => {
                write!(f, "index path is not valid UTF-8: {}", path.display())
            }
            StoreError::Unreadable { path, reason } => {
                write!(f, "cannot read the index at {}: {reason}", path.display())
            }
            StoreError::SchemaVersion { found: 0, expected } => write!(
                f,
                "index format version 0; this Tessera reads version {expected} \
                 (0: no store version could be read: not a Tessera index, or unreadable)"
            ),
            StoreError::SchemaVersion { found, expected } if 0 < *found && found < expected => write!(
                f,
                "index format version {found}; this Tessera reads version {expected}; \
                 run `{PROGRAM_NAME} sync` to upgrade the index"
            ),
            StoreError::SchemaVersion { found, expected } => {
                write!(f, "index format version {found}; this Tessera reads version {expected}")
            }
            StoreError::ReadOnly => write!(f, "the index was opened for reading; writes need the builder"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StoreError::Kit(err) => Some(err),
            StoreError::Row(err) => Some(err),
            StoreError::Wsl(err) => Some(err),
            _ => None,
        }
    }
}
