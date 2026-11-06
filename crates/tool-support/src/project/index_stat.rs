//! `IndexStat`: what the file system says about an index's files.

/// The size and modification time of the index database and its write-ahead log, read without opening either
/// (`stat_index`). Two stats that differ mean a write reached the files in between; equal stats do not prove none
/// did (a write within the clock's resolution that leaves the sizes alone). `codegraph_status` prints the database's
/// size from it, and `--fresh` and `--checkpoint` compare it to tell whether the index moved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IndexStat {
    /// The database file's size in bytes; 0 when it cannot be read.
    pub db_bytes: u64,
    /// The database file's modification time in milliseconds since the epoch; `None` when it cannot be read.
    pub db_modified_ms: Option<i64>,
    /// The `-wal` file's size in bytes; 0 when there is none.
    pub wal_bytes: u64,
    /// The `-wal` file's modification time in milliseconds since the epoch; `None` when there is none.
    pub wal_modified_ms: Option<i64>,
}
