//! `remove_staged`: remove a seed's staged copy, SQLite's side files of it and its staged sidecar copies.

use std::path::Path;

use super::side_file::side_file;

/// Remove `staged` and its `-journal`, `-wal` and `-shm`, each if present, and every `<staged>-search*` in its
/// folder (`stage_search_sidecar`'s copies). They carry this process's pid and a random tag (`staging_name`), so
/// they are never another seeder's.
pub(super) fn remove_staged(staged: &Path) {
    for suffix in ["", "-journal", "-wal", "-shm"] {
        let _ = std::fs::remove_file(side_file(staged, suffix));
    }
    let (Some(dir), Some(name)) = (staged.parent(), staged.file_name().and_then(|name| name.to_str())) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let prefix = format!("{name}-search");
    for entry in entries.flatten() {
        if entry.file_name().to_str().is_some_and(|entry_name| entry_name.starts_with(&prefix)) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}
