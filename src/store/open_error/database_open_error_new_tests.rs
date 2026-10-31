//! `DatabaseOpenError::new`: the code's name comes from the extended code.

use std::path::Path;

use super::DatabaseOpenError;

#[test]
fn keeps_the_reason_the_code_and_the_path() {
    let err = DatabaseOpenError::new("database is locked", 517, Path::new("/p/codegraph.db"));
    assert_eq!(err.reason, "database is locked");
    assert_eq!(err.extended_code, 517);
    assert_eq!(err.sqlite_code, "SQLITE_BUSY");
    assert_eq!(err.db_path, Path::new("/p/codegraph.db"));
}
