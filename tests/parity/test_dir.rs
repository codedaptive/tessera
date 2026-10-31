//! A scratch folder for one test, under the system temp dir, removed when the test ends. A test helper: the tests
//! that use it are its tests. `new`, `write`, `read` and the removal on drop are in test_dir_<name>.rs.
use std::path::PathBuf;

/// A folder this test made and owns, at `path`.
pub struct TestDir {
    pub path: PathBuf,
}
