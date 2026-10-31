//! `open_failure`: SQLite failures become `DatabaseOpenError`, the rest stays as it is.

use std::path::Path;

use super::{open_failure, ConnectionError};

const DB_PATH: &str = "/projects/app/.codegraph/codegraph.db";

#[test]
fn a_sqlite_failure_is_named_with_its_code_and_path() {
    let err = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(5),
        Some("database is locked".to_string()),
    );
    let ConnectionError::Open(open) = open_failure(err, Path::new(DB_PATH)) else {
        panic!("expected a DatabaseOpenError");
    };
    assert_eq!(open.sqlite_code, "SQLITE_BUSY");
    assert_eq!(open.reason, "database is locked");
    assert_eq!(open.db_path, Path::new(DB_PATH));
}

#[test]
fn rusqlites_path_suffix_on_cantopen_is_dropped() {
    let err = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(14),
        Some(format!("unable to open database file: {DB_PATH}")),
    );
    let ConnectionError::Open(open) = open_failure(err, Path::new(DB_PATH)) else {
        panic!("expected a DatabaseOpenError");
    };
    assert_eq!(open.reason, "unable to open database file");
    assert_eq!(
        open.to_string().matches(DB_PATH).count(),
        1,
        "the path appears once"
    );
}

#[test]
fn leaves_alone_what_sqlite_did_not_report() {
    let err = rusqlite::Error::InvalidQuery;
    assert!(matches!(
        open_failure(err, Path::new(DB_PATH)),
        ConnectionError::Sqlite(rusqlite::Error::InvalidQuery)
    ));
}

#[test]
fn an_io_error_off_wsl_stays_the_named_sqlite_error() {
    let err = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(3850),
        Some("disk I/O error".to_string()),
    );
    if !cfg!(target_os = "linux") {
        let ConnectionError::Open(open) = open_failure(err, Path::new(DB_PATH)) else {
            panic!("expected a DatabaseOpenError off WSL");
        };
        assert!(open.to_string().contains(": disk I/O error (SQLITE_IOERR)."));
        assert!(!open.to_string().contains("CODEGRAPH_DIR"));
    }
}
