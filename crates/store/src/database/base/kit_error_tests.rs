//! `kit_error`: a Kit error stays a Kit error off a WSL Windows drive.

use std::path::Path;

use persistence_kit::StorageError;

use crate::store::database::base::kit_error::kit_error;
use crate::store::database::StoreError;

#[test]
fn an_io_error_off_wsl_stays_a_kit_error() {
    let err = StorageError::BackendError {
        underlying: "disk I/O error".into(),
    };
    if !cfg!(target_os = "linux") {
        assert!(matches!(
            kit_error(err, Path::new("/mnt/c/a/.codegraph/tessera.db")),
            StoreError::Kit(_)
        ));
    }
}

#[test]
fn any_other_error_is_a_kit_error() {
    let err = StorageError::BackendError {
        underlying: "database is locked".into(),
    };
    assert!(matches!(
        kit_error(err, Path::new("/p/.codegraph/tessera.db")),
        StoreError::Kit(_)
    ));
}
