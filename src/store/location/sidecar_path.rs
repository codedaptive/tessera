//! `sidecar_path`: one of SQLite's files beside the index file.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// `db_path` with `suffix` appended to its last component: `codegraph.db-wal` for `-wal`, `codegraph.db-shm` for
/// `-shm`. SQLite names its write-ahead log and shared-memory index this way.
pub(in crate::store) fn sidecar_path(db_path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(db_path.as_os_str());
    name.push(suffix);
    PathBuf::from(name)
}
