//! `take_index_lock`: the index's writer lock for the prompt hook's vocab heal.

use std::path::{Path, PathBuf};

use ::host_lock::writer::{
    read_index_identity_at_database, release_writer_lock_at_path, try_acquire_writer_lock_at_path, WriterAcquire,
    WRITER_LOCK_FILE,
};
use ::shared::git::canonical_with_missing_tail;

/// Releases the writer lock when dropped.
struct HeldIndexLock(PathBuf);

impl Drop for HeldIndexLock {
    fn drop(&mut self) {
        release_writer_lock_at_path(&self.0);
    }
}

/// Takes `writer.pid` beside the index at `db_path` in mode `vocab-heal`, the lock every index and sync takes while
/// it writes: `Some(guard)` when taken (dropping it releases the lock), `None` when another live writer holds it
/// (or its record cannot be read), and the lock file's error otherwise.
pub(super) fn take_index_lock(root: &Path, db_path: &Path) -> std::io::Result<Option<impl Drop>> {
    let db = canonical_with_missing_tail(db_path);
    let acquired = try_acquire_writer_lock_at_path(root, &db.with_file_name(WRITER_LOCK_FILE), "vocab-heal", || {
        read_index_identity_at_database(&db)
    })?;
    Ok(match acquired {
        WriterAcquire::Acquired { pid_path, .. } => Some(HeldIndexLock(pid_path)),
        WriterAcquire::Taken { .. } => None,
    })
}
