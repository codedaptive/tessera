//! Marking the writer caught up.

use super::{read_writer_lock, writer_pid_path, WRITER_LOCK_FILE};
use crate::lockfile::write_exclusive_temp;
use std::path::Path;

/// Rewrites this process's `writer.pid` on `project_root` with `ready: true`, keeping its stamp, as the fork's
/// `markWriterReady`: through a private temp file renamed over the lock, so no reader sees it partly written.
/// Nothing is written when the lock is not this process's or is already marked ready.
pub fn mark_writer_ready(project_root: &Path) -> std::io::Result<()> {
    let Some(mut info) = read_writer_lock(project_root, WRITER_LOCK_FILE) else {
        return Ok(());
    };
    if info.pid != std::process::id() {
        return Ok(());
    }
    if info.ready == Some(true) {
        return Ok(());
    }
    info.ready = Some(true);
    let pid_path = writer_pid_path(project_root, WRITER_LOCK_FILE);
    let body = serde_json::to_string(&info).unwrap_or_default() + "\n";
    let tmp = write_exclusive_temp(&pid_path, &body)?;
    let renamed = std::fs::rename(&tmp, &pid_path);
    let _ = std::fs::remove_file(&tmp);
    renamed
}
