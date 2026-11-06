//! `delta_path`: the sidecar's delta tier file.

use std::path::{Path, PathBuf};

/// The delta tier beside `sidecar`: the Kit's posting tables for the nodes synced since the last rebuild. It is a
/// file of its own because the Kit writes it on its own connection, which must not wait on the lock the sidecar
/// connection holds for the same batch.
pub(super) fn delta_path(sidecar: &Path) -> PathBuf {
    sidecar.with_file_name("tessera-search-delta.db")
}
