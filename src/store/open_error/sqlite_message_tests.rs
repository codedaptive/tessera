//! `sqlite_message`: SQLite's own text first, its generic text second.

use super::sqlite_message;

#[test]
fn takes_sqlites_message_when_it_left_one() {
    let err = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(5),
        Some("database is locked".to_string()),
    );
    assert_eq!(sqlite_message(&err), "database is locked");
}

#[test]
fn falls_back_to_the_codes_generic_text() {
    let err = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(26), None);
    assert_eq!(sqlite_message(&err), "file is not a database");
}

#[test]
fn an_error_rusqlite_raised_gives_rusqlites_text() {
    let err = rusqlite::Error::QueryReturnedNoRows;
    assert_eq!(sqlite_message(&err), err.to_string());
}
