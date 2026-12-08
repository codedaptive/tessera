//! `lock_unavailable`: whether another process owns a root's writes now.

use std::path::Path;

use crate::folder::{is_rebuild_in_progress_in, lock_path_in, read_writer_lock_in};
use ::host_lock::lockfile::is_process_alive;
use ::host_lock::writer::writer_lock_held_message;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::watch_sync::WatchSyncError;

/// `LockUnavailable` (the fork's `LockUnavailableError`) when another live process holds `rebuild.pid` of `root`'s
/// index in `folder` (an index rebuild) or its `writer.pid` (that folder's lock files: `lock_path_in`); `None` when the root is free for this process to write. A sync job asks
/// this before it writes, so its failure is the quiet, retried kind rather than a store error.
pub(super) fn lock_unavailable(root: &Path, folder: Option<&str>) -> Option<WatchSyncError> {
    if is_rebuild_in_progress_in(root, folder) {
        let pid_path = lock_path_in(root, folder, REBUILD_LOCK_FILE);
        return Some(WatchSyncError::LockUnavailable(format!("an index rebuild holds {}", pid_path.display())));
    }
    let holder = read_writer_lock_in(root, folder, WRITER_LOCK_FILE)?;
    if holder.pid == std::process::id() || !is_process_alive(holder.pid) {
        return None;
    }
    let message = writer_lock_held_message(Some(&holder), &lock_path_in(root, folder, WRITER_LOCK_FILE));
    Some(WatchSyncError::LockUnavailable(message))
}
