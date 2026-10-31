//! Fixtures for the index unit tests.

use std::path::{Path, PathBuf};

use super::{IndexResult, IndexTimings, ResolutionOutcome};
use crate::store::Store;
use crate::sync::git::fake_git::temp_dir;

/// A result with every count zero, as `index_repo` starts one.
pub(super) fn empty_result() -> IndexResult {
    IndexResult {
        success: false,
        cancelled: false,
        files_discovered: 0,
        files_indexed: 0,
        files_unsupported: 0,
        files_skipped: 0,
        files_errored: 0,
        nodes_created: 0,
        edges_created: 0,
        references_stored: 0,
        errors: Vec::new(),
        resolution: ResolutionOutcome::NotRun { reason: String::new() },
        timings: IndexTimings::default(),
    }
}

/// Writes `body` to `root`/`rel`, creating its folders.
pub(super) fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// A fresh temp folder and an empty store in it.
pub(super) fn store_in(name: &str) -> (PathBuf, Store) {
    let dir = temp_dir(name);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (dir, store)
}
