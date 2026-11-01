//! `StoreError`: messages and sources.

use std::error::Error;
use std::path::PathBuf;

use persistence_kit::StorageError;

use crate::store::database::StoreError;

#[test]
fn messages_say_what_failed() {
    let none = StoreError::NoIndex {
        path: PathBuf::from("/p/tessera.db"),
    };
    assert_eq!(none.to_string(), "no index at /p/tessera.db");
    let version = StoreError::SchemaVersion {
        found: 0,
        expected: 1,
    };
    assert!(version
        .to_string()
        .starts_with("index format version 0; this Tessera reads version 1"));
    assert!(StoreError::ReadOnly
        .to_string()
        .contains("opened for reading"));
}

#[test]
fn a_kit_error_is_the_source() {
    let err = StoreError::Kit(StorageError::BackendError {
        underlying: "boom".into(),
    });
    assert!(err.source().is_some());
    assert!(StoreError::ReadOnly.source().is_none());
}

#[test]
fn an_unreadable_file_names_its_path_and_reason() {
    let err = StoreError::Unreadable {
        path: PathBuf::from("/p/tessera.db"),
        reason: "Is a directory".into(),
    };
    assert_eq!(
        err.to_string(),
        "cannot read the index at /p/tessera.db: Is a directory"
    );
}
