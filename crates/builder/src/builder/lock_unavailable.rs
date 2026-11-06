//! `lock_unavailable`: whether another process owns a root's writes now.

use std::path::Path;

use ::host_lock::lockfile::is_process_alive;
use ::host_lock::writer::is_rebuild_in_progress;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::writer_lock_held_message;
use ::host_lock::writer::writer_pid_path;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::watch_sync::WatchSyncError;

/// `LockUnavailable` (the fork's `LockUnavailableError`) when another live process holds `rebuild.pid` of `root`
/// (an index rebuild) or its `writer.pid`; `None` when the root is free for this process to write. A sync job asks
/// this before it writes, so its failure is the quiet, retried kind rather than a store error.
pub(super) fn lock_unavailable(root: &Path) -> Option<WatchSyncError> {
    if is_rebuild_in_progress(root) {
        let pid_path = writer_pid_path(root, REBUILD_LOCK_FILE);
        return Some(WatchSyncError::LockUnavailable(format!("an index rebuild holds {}", pid_path.display())));
    }
    let holder = read_writer_lock(root, WRITER_LOCK_FILE)?;
    if holder.pid == std::process::id() || !is_process_alive(holder.pid) {
        return None;
    }
    let message = writer_lock_held_message(Some(&holder), &writer_pid_path(root, WRITER_LOCK_FILE));
    Some(WatchSyncError::LockUnavailable(message))
}
