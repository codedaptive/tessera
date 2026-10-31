//! Letting go of a writer lock.

use super::{decode_writer_lock, writer_pid_path};
use std::path::Path;

/// Removes `lock_file` of `project_root` if its record is this process's, as the fork's `releaseWriterLock`.
/// Best effort: a lock left behind names a dead pid once this process exits, which makes it stale.
pub fn release_writer_lock(project_root: &Path, lock_file: &str) {
    let pid_path = writer_pid_path(project_root, lock_file);
    let ours = std::fs::read_to_string(&pid_path)
        .ok()
        .and_then(|raw| decode_writer_lock(&raw, None))
        .is_some_and(|info| info.pid == std::process::id());
    if ours {
        let _ = std::fs::remove_file(&pid_path);
    }
}
