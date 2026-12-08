//! `delta_path`: the sidecar's delta tier file.

use std::path::{Path, PathBuf};

/// The delta tier beside `sidecar`: the Kit's posting tables for the nodes synced since the last rebuild. It is a
/// file of its own with a connection of its own, so `commit` can nest the delta's transaction inside the sidecar's
/// without the one waiting on the other's lock. The writer's first `commit` creates it.
pub(super) fn delta_path(sidecar: &Path) -> PathBuf {
    sidecar.with_file_name("tessera-search-delta.db")
}
