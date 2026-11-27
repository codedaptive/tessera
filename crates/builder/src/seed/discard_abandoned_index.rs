//! `discard_abandoned_index`: remove the index a killed build left behind.

use std::io::ErrorKind;
use std::path::Path;

use host_lock::writer::{
    release_writer_lock, try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE,
};
use store::location::database_path;

use super::is_unfinished_index;

/// The writer-lock mode this call's records carry.
const DISCARD_LOCK_MODE: &str = "seed";

/// Discard the abandoned index of `root` (`is_abandoned_index`): take its `rebuild.pid` (so no reader opens it
/// meanwhile) and its `writer.pid` (so no writer is mid-index; the fork takes `codegraph.lock`, which Tessera does
/// not have), check again that its state reads as unfinished, then remove everything in its data folder but
/// `.gitignore` and those two locks, and release the locks this call took. True when the index is gone (it may
/// already have been); false when a rebuild holds the root (`rebuild_held`: this call's release of `rebuild.pid`,
/// which names the same pid, would end its fence), when a live process holds either lock, when the state no longer
/// reads as unfinished, or when an entry could not be removed. The `rebuild_held` check is made once, on entry: it
/// does not keep a fence of this process off while the call runs. The caller must make sure no hold or fence of
/// this builder takes `root` meanwhile: taking a lock answers Acquired for this process's own record, and this call
/// then releases it. That is why the builder calls it (`discard_abandoned_root`) only for a root it has no hold of,
/// marked `building` and `discarding`, which keep a hold and a fence off until it returns.
/// The fork's `discardAbandonedIndex` (`4fdda779 seed.ts:305-341`).
pub fn discard_abandoned_index(root: &Path, rebuild_held: &dyn Fn(&Path) -> bool) -> bool {
    let db = database_path(root);
    if !db.exists() {
        return true;
    }
    if rebuild_held(root) || !take_lock(root, REBUILD_LOCK_FILE) {
        return false;
    }
    let discarded = take_lock(root, WRITER_LOCK_FILE) && {
        let removed = is_unfinished_index(&db) && db.parent().is_some_and(clear_data_folder);
        release_writer_lock(root, WRITER_LOCK_FILE);
        removed
    };
    release_writer_lock(root, REBUILD_LOCK_FILE);
    discarded
}

/// Whether this call now holds `lock_file` of `root`.
fn take_lock(root: &Path, lock_file: &str) -> bool {
    matches!(
        try_acquire_writer_lock(root, DISCARD_LOCK_MODE, lock_file),
        Ok(WriterAcquire::Acquired { .. })
    )
}

/// The entries of the data folder a discard keeps.
const KEPT: [&str; 3] = [".gitignore", REBUILD_LOCK_FILE, WRITER_LOCK_FILE];

/// Remove every entry of `dir` but `KEPT`, folders with their contents; true when each is gone.
fn clear_data_folder(dir: &Path) -> bool {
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
