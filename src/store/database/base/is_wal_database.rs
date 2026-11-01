//! `is_wal_database`: whether a file is a SQLite database already in WAL mode, read from its header.

use std::io::Read;
use std::path::Path;

use crate::store::database::base::store_error::StoreError;

/// The first 16 bytes of every SQLite database file.
const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// The header bytes holding the file format's write and read versions: 2 and 2 mean WAL.
const FORMAT_VERSIONS: std::ops::Range<usize> = 18..20;
const WAL: [u8; 2] = [2, 2];

/// True when `path` starts with SQLite's header and its format versions say WAL. Every store file is in WAL
/// (PersistenceKit sets it on every connection). A reader asks this before it connects: the Kit's connection setup
/// runs `PRAGMA journal_mode=WAL`, which rewrites the header of a file in another mode and turns an empty file into a
/// database, and a reader must not change the file. A file shorter than the header is false. A file that cannot be
/// read is `StoreError::Unreadable`.
pub(in crate::store::database) fn is_wal_database(path: &Path) -> Result<bool, StoreError> {
    let unreadable = |err: std::io::Error| StoreError::Unreadable {
        path: path.to_path_buf(),
        reason: err.to_string(),
    };
    let mut header = Vec::with_capacity(FORMAT_VERSIONS.end);
    std::fs::File::open(path)
        .map_err(unreadable)?
        .take(FORMAT_VERSIONS.end as u64)
        .read_to_end(&mut header)
        .map_err(unreadable)?;
    Ok(header.len() == FORMAT_VERSIONS.end
        && header.starts_with(SQLITE_MAGIC)
        && header[FORMAT_VERSIONS] == WAL)
}
