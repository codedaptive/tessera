//! `is_sqlite_io_error`: the fork's wsl-shared-index `isSqliteIoError` cases.

use super::is_sqlite_io_error::is_sqlite_io_error;

fn failure(extended_code: i32, message: &str) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(extended_code),
        Some(message.to_string()),
    )
}

#[test]
fn matches_the_whole_ioerr_family_by_its_extended_code() {
    for code in [10, 522, 3850, 4618, 5130] {
        assert!(is_sqlite_io_error(&failure(code, "x")), "code {code}");
    }
}

#[test]
fn does_not_match_other_sqlite_failures() {
    // BUSY, CORRUPT, CANTOPEN, UNIQUE constraint, each with the I/O message to show the code decides.
    for code in [5, 11, 14, 2067] {
        assert!(
            !is_sqlite_io_error(&failure(code, "disk I/O error")),
            "code {code}"
        );
    }
}

#[test]
fn falls_back_to_the_message_when_no_code_survived() {
    // An error rusqlite raised around one SQLite reported: its text survives, its code does not.
    let wrapped = |text: &str| {
        rusqlite::Error::ToSqlConversionFailure(Box::new(std::io::Error::other(text.to_string())))
    };
    assert!(is_sqlite_io_error(&wrapped("disk I/O error")));
    assert!(is_sqlite_io_error(&wrapped("Disk I/O Error")));
    assert!(!is_sqlite_io_error(&wrapped("database is locked")));
}
