//! `DatabaseOpenError`: the fork's sqlite-open-error "naming a failed open" cases.

use std::path::Path;

use super::DatabaseOpenError;

const DB_PATH: &str = "/projects/app/.codegraph/codegraph.db";

#[test]
fn reports_each_code_with_the_path_and_a_hint() {
    let cases = [
        (14, "unable to open database file", "SQLITE_CANTOPEN", "Check that the folder exists"),
        (526, "unable to open database file", "SQLITE_CANTOPEN", "holds the file open"),
        (10, "disk I/O error", "SQLITE_IOERR", "network share"),
        (3850, "disk I/O error", "SQLITE_IOERR", "local disk"),
        (5, "database is locked", "SQLITE_BUSY", "locked"),
        (26, "file is not a database", "SQLITE_NOTADB", "codegraph init"),
        (11, "database disk image is malformed", "SQLITE_CORRUPT", "codegraph index"),
        (8, "attempt to write a readonly database", "SQLITE_READONLY", "read-only"),
    ];
    for (code, reason, name, hint) in cases {
        let err = DatabaseOpenError::new(reason, code, Path::new(DB_PATH));
        let message = err.to_string();
        assert!(message.contains(DB_PATH), "{message}");
        assert!(message.contains(&format!("{reason} ({name}).")), "{message}");
        assert!(message.contains(hint), "{message}");
        assert_eq!(err.sqlite_code, name);
        assert_eq!(err.extended_code, code);
    }
}

#[test]
fn names_a_code_it_has_no_hint_for_without_one() {
    let err = DatabaseOpenError::new("no such table: nodes", 1, Path::new(DB_PATH));
    assert_eq!(
        err.to_string(),
        format!("Could not open the CodeGraph database at {DB_PATH}: no such table: nodes (SQLITE_ERROR).")
    );
}

#[test]
fn the_hint_follows_after_one_space() {
    let err = DatabaseOpenError::new("disk I/O error", 10, Path::new(DB_PATH));
    assert_eq!(
        err.to_string(),
        format!(
            "Could not open the CodeGraph database at {DB_PATH}: disk I/O error (SQLITE_IOERR). SQLite could not \
             read or write the file. On a network share, or another filesystem without reliable file locking, keep \
             the project and its index on a local disk."
        )
    );
}
