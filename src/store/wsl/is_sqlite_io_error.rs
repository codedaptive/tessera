//! `is_sqlite_io_error`: whether an error is SQLite's I/O failure (the fork's `isSqliteIoError`).

/// SQLite's primary result code for an I/O failure. Extended codes keep it in their low byte.
const SQLITE_IOERR: i32 = 10;

/// True for the whole `SQLITE_IOERR` family: SQLite reports the extended code (`SQLITE_IOERR_LOCK` is 3850,
/// `SQLITE_IOERR_SHMMAP` 5130), whose low byte is the primary one. An error that carries no SQLite code is matched
/// by SQLite's message for the family, "disk I/O error", in any case.
pub(in crate::store) fn is_sqlite_io_error(err: &rusqlite::Error) -> bool {
    match err {
        rusqlite::Error::SqliteFailure(failure, _) => failure.extended_code & 0xff == SQLITE_IOERR,
        other => other.to_string().to_lowercase().contains("disk i/o error"),
    }
}
