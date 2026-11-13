//! `remove_staged`: remove a seed's staged copy and SQLite's side files of it.

use std::path::Path;

use super::side_file::side_file;

/// Remove `staged` and its `-journal`, `-wal` and `-shm`, each if present. They carry this process's pid and a
/// random tag (`staging_name`), so they are never another seeder's.
pub(super) fn remove_staged(staged: &Path) {
    for suffix in ["", "-journal", "-wal", "-shm"] {
        let _ = std::fs::remove_file(side_file(staged, suffix));
    }
}
