//! `open_hint`: a hint for the common failures and none for the rest.

use super::open_hint::open_hint;

#[test]
fn the_common_failures_have_a_hint() {
    for code in [
        "SQLITE_BUSY",
        "SQLITE_PERM",
        "SQLITE_READONLY",
        "SQLITE_IOERR",
        "SQLITE_CORRUPT",
        "SQLITE_FULL",
        "SQLITE_CANTOPEN",
        "SQLITE_NOTADB",
    ] {
        assert!(open_hint(code).is_some(), "{code}");
    }
}

#[test]
fn other_codes_have_none() {
    assert_eq!(open_hint("SQLITE_ERROR"), None);
    assert_eq!(open_hint("SQLite error 283"), None);
}
