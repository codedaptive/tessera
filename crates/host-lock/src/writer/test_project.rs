//! A project with an index for the writer-lock tests.

use crate::shared::test_repo::TempDir;
use std::path::PathBuf;

/// A temp project at `<tmp>/<name>` with `.codegraph/codegraph.db`; returns the temp dir and the root.
pub fn project(tag: &str, name: &str) -> (TempDir, PathBuf) {
    let tmp = TempDir::new(tag);
    let root = tmp.join(name);
    std::fs::create_dir_all(root.join(".codegraph")).unwrap();
    std::fs::write(root.join(".codegraph/codegraph.db"), "db").unwrap();
    (tmp, root)
}
