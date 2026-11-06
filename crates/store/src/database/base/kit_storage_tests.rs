//! `kit_storage`: a connection on a path; a non-UTF-8 path is refused.

use crate::store::database::base::kit_storage::kit_storage;
use crate::store::database::StoreError;
use crate::store::test_dir::TestDir;

#[test]
fn opens_a_connection_creating_the_file() {
    let dir = TestDir::new("kit-storage");
    assert!(kit_storage(&dir.join("x.db"), 1.0).is_ok());
    assert!(dir.join("x.db").is_file());
}

#[cfg(unix)]
#[test]
fn a_path_that_is_not_utf8_is_invalid() {
    use std::os::unix::ffi::OsStrExt;
    let path = std::path::Path::new(std::ffi::OsStr::from_bytes(b"/tmp/\xff.db"));
    assert!(matches!(
        kit_storage(path, 1.0),
        Err(StoreError::InvalidPath { .. })
    ));
}
