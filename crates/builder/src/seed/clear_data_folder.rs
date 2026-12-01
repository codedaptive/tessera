//! `clear_data_folder`: empty a root's data folder but for its `.gitignore` and its two lock files.

use std::io::ErrorKind;
use std::path::Path;

use host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};

/// The entries of the data folder a clear keeps.
const KEPT: [&str; 3] = [".gitignore", REBUILD_LOCK_FILE, WRITER_LOCK_FILE];

/// Remove every entry of `dir` but `KEPT`, folders with their contents; true when each is gone.
pub(super) fn clear_data_folder(dir: &Path) -> bool {
    let Ok(mut entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.all(|entry| {
        let Ok(entry) = entry else {
            return false;
        };
        let name = entry.file_name();
        if KEPT.iter().any(|kept| name == *kept) {
            return true;
        }
        let removed = match entry.file_type() {
            Ok(kind) if kind.is_dir() => std::fs::remove_dir_all(entry.path()),
            _ => std::fs::remove_file(entry.path()),
        };
        match removed {
            Err(error) => error.kind() == ErrorKind::NotFound,
            Ok(()) => true,
        }
    })
}
