//! A project with an index for the writer-lock tests.

use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;
use std::path::PathBuf;

/// A temp project at `<tmp>/<name>` with the store's default database; returns the temp dir and the root.
pub fn project(tag: &str, name: &str) -> (TempDir, PathBuf) {
    let tmp = TempDir::new(tag);
    let root = tmp.join(name);
    let db = database_path_in(&root, None);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(db, "db").unwrap();
    (tmp, root)
}
