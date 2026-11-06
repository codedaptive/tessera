//! A `TestDir` is removed, with everything in it, when the test that made it ends.
use std::fs;

use crate::test_dir::TestDir;

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
