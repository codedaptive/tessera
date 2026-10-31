//! `ConnectionError`: each variant's message.

use std::path::PathBuf;

use super::{ConnectionError, DatabaseOpenError};

#[test]
fn not_found_says_so_with_the_path() {
    let err = ConnectionError::NotFound {
        db_path: PathBuf::from("/p/codegraph.db"),
    };
    assert_eq!(err.to_string(), "Database not found: /p/codegraph.db");
}

#[test]
fn open_and_io_errors_show_their_cause() {
    let open = ConnectionError::Open(DatabaseOpenError::new(
        "database is locked",
        5,
        &PathBuf::from("/p/codegraph.db"),
    ));
    assert!(open.to_string().starts_with("Could not open the CodeGraph database at /p/codegraph.db"));
    let io = ConnectionError::Io {
        path: PathBuf::from("/p"),
        source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"),
    };
    assert_eq!(io.to_string(), "Could not create /p: denied");
}
