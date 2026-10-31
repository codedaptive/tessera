//! `call_failure`: a failed call stays SQLite's error off WSL.

use std::path::Path;

use super::{call_failure, ConnectionError};

#[test]
fn a_failed_call_is_reported_as_it_is() {
    let err = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(1),
        Some("no such table: nodes".to_string()),
    );
    let reported = call_failure(err, Path::new("/p/.codegraph/codegraph.db"));
    let ConnectionError::Sqlite(inner) = reported else {
        panic!("expected the SQLite error");
    };
    assert_eq!(inner.to_string(), "no such table: nodes");
}
