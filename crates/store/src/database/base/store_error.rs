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
    /// `Store::open_reader` or `Store::open_writer` was asked to open an overlay, which opens only as a
    /// `LayeredStore` over its base.
    OverlayNeedsBase {
        /// The overlay's path.
        path: PathBuf,
    },
    /// A `LayeredStore` read found its overlay unpinned, or pinned to a base content revision other than the base's
    /// current one: the overlay was built over another base, so it answers nothing until it is rebuilt.
    StaleLayer {
        /// The base content revision the overlay is pinned to, or `None` when it has no pin.
        pinned: Option<u64>,
        /// The base's current content revision.
        base: u64,
    },
    /// `LayeredStore::open` or `LayeredStore::open_reader` was asked to open a file that is not marked as an overlay.
    NotAnOverlay {
        /// The path asked for.
        path: PathBuf,
    },
    /// `LayeredStore::create` was asked to create an overlay at a path where a file already exists.
    LayerExists {
        /// The path asked for.
        path: PathBuf,
    },
    /// A call that names rows by row id (`call`, the `Store` method) was asked of an overlay write handle
    /// (`LayeredStore::into_store`): a row-id write, or a read whose answer carries the row ids such a write takes.
    /// A base row id is never written into an overlay.
    RowIdOnOverlay {
        /// The `Store` method asked for.
        call: &'static str,
    },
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
            StoreError::OverlayNeedsBase { path } => {
                write!(f, "the index at {} is an overlay; it opens only over its base", path.display())
            }
            StoreError::StaleLayer { pinned: Some(pinned), base } => write!(
                f,
                "the overlay is pinned to base content revision {pinned}, but the base is at {base}; \
                 rebuild the overlay"
            ),
            StoreError::StaleLayer { pinned: None, base } => write!(
                f,
                "the overlay is not pinned to a base content revision (the base is at {base}); rebuild the overlay"
            ),
            StoreError::NotAnOverlay { path } => write!(f, "the index at {} is not an overlay", path.display()),
            StoreError::LayerExists { path } => {
                write!(f, "a file already exists at {}; an overlay is created only at a new path", path.display())
            }
            StoreError::RowIdOnOverlay { call } => {
                write!(f, "`{call}` names rows by row id and is refused on an overlay write handle")
            }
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
