//! Fixtures for the search sink unit tests: a store holding real extracted files.

use std::collections::HashMap;

use crate::store::Store;
use crate::sync::git::fake_git::temp_dir;
use crate::sync::git::test_dir::TestDir;
use crate::sync::{extract_one, write_bundles};

/// A fresh temp folder with a store in it holding the Rust `files` (path, body), extracted as a build would.
pub(super) fn store_with(name: &str, files: &[(&str, &str)]) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let root = dir.join("project");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    for (path, body) in files {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, body).unwrap();
        let bundle = extract_one(&root, path, &HashMap::new(), 7, &[]);
        write_bundles(&store, &[bundle]).unwrap();
    }
    (dir, store)
}
