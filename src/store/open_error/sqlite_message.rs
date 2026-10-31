//! `sqlite_message`: the text SQLite gave for a failure.

/// SQLite's own message for `err` (`sqlite3_errmsg`, such as "database is locked"), or, when SQLite left none, its
/// generic text for the code (`sqlite3_errstr`). An error raised by rusqlite rather than SQLite gives rusqlite's
/// text.
pub(in crate::store) fn sqlite_message(err: &rusqlite::Error) -> String {
    match err {
        rusqlite::Error::SqliteFailure(_, Some(message)) => message.clone(),
        rusqlite::Error::SqliteFailure(failure, None) => {
            rusqlite::ffi::code_to_str(failure.extended_code).to_string()
        }
        other => other.to_string(),
    }
}
