//! Fixtures for the index unit tests.

use std::path::Path;

use super::new_index_result::new_index_result;
use super::IndexResult;
use crate::store::Store;
use crate::sync::git::fake_git::temp_dir;
use crate::sync::git::test_dir::TestDir;

/// A result with every count zero, as `index_repo` starts one.
pub(super) fn empty_result() -> IndexResult {
    new_index_result(0, 0.0)
}

/// Writes `body` to `root`/`rel`, creating its folders.
pub(super) fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// A fresh temp folder and an empty store in it.
pub(super) fn store_in(name: &str) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (dir, store)
}
