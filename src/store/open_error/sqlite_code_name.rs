//! `sqlite_code_name`: SQLite's name for a result code.

/// SQLite's primary result codes, by number.
const SQLITE_CODE_NAMES: [&str; 27] = [
    "SQLITE_OK",
    "SQLITE_ERROR",
    "SQLITE_INTERNAL",
    "SQLITE_PERM",
    "SQLITE_ABORT",
    "SQLITE_BUSY",
    "SQLITE_LOCKED",
    "SQLITE_NOMEM",
    "SQLITE_READONLY",
    "SQLITE_INTERRUPT",
    "SQLITE_IOERR",
    "SQLITE_CORRUPT",
    "SQLITE_NOTFOUND",
    "SQLITE_FULL",
    "SQLITE_CANTOPEN",
    "SQLITE_PROTOCOL",
    "SQLITE_EMPTY",
    "SQLITE_SCHEMA",
    "SQLITE_TOOBIG",
    "SQLITE_CONSTRAINT",
    "SQLITE_MISMATCH",
    "SQLITE_MISUSE",
    "SQLITE_NOLFS",
    "SQLITE_AUTH",
    "SQLITE_FORMAT",
    "SQLITE_RANGE",
    "SQLITE_NOTADB",
];

/// The name of the primary code in `extended_code`'s low byte (`SQLITE_CANTOPEN` for 14 and for 526), or
/// `SQLite error <extended_code>` for a primary code past `SQLITE_NOTADB`, as the fork's `DatabaseOpenError` names
/// it.
pub(super) fn sqlite_code_name(extended_code: i32) -> String {
    let primary = (extended_code & 0xff) as usize;
    match SQLITE_CODE_NAMES.get(primary) {
        Some(name) => (*name).to_string(),
        None => format!("SQLite error {extended_code}"),
    }
}
