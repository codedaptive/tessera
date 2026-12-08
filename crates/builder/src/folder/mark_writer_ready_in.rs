//! `mark_writer_ready_in`: mark this process's writer lock of a root in a request's folder caught up.

use std::io;
use std::path::Path;

use host_lock::lockfile::write_exclusive_temp;
use host_lock::writer::{mark_writer_ready, WRITER_LOCK_FILE};

use super::{lock_path_in, named_folder, read_writer_lock_in};

/// For the default folder, host_lock's `mark_writer_ready`. For a named folder, the same steps on that folder's
/// `writer.pid`: when its record is this process's, it is rewritten with `ready: true`, keeping its stamp, through a
/// private temp file renamed over the lock so no reader sees it partly written. Nothing when the lock is not this
/// process's.
pub(crate) fn mark_writer_ready_in(root: &Path, folder: Option<&str>) -> io::Result<()> {
    if named_folder(folder).is_none() {
        return mark_writer_ready(root);
    }
    let Some(mut info) = read_writer_lock_in(root, folder, WRITER_LOCK_FILE) else {
        return Ok(());
    };
    if info.pid != std::process::id() {
        return Ok(());
    }
    info.ready = Some(true);
    let pid_path = lock_path_in(root, folder, WRITER_LOCK_FILE);
    let body = serde_json::to_string(&info).map_err(io::Error::other)? + "\n";
    let tmp = write_exclusive_temp(&pid_path, &body)?;
    let renamed = std::fs::rename(&tmp, &pid_path);
    let _ = std::fs::remove_file(&tmp);
    renamed
}
