//! `DbFileKind`: what is at a database path, as `classify_db_file` finds it.

/// What `classify_db_file` found at a database path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbFileKind {
    /// Nothing is at the path, or a directory is.
    NoFile,
    /// A nonempty regular file with no plaintext SQLite header and no readable key to decode it. Foreign bytes and
    /// an encrypted index whose `db.key` is missing, unreadable or wrong answer the same: the Kit cannot tell them
    /// apart.
    NotSqlite,
    /// A SQLite file, possibly empty, with no version recorded for the store.
    NoStoreVersion,
    /// A SQLite file with this version recorded for the store (`STORE_KIT_ID`); never 0.
    StoreVersion(i32),
}
