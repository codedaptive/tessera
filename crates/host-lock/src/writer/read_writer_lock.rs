//! Reading a writer lock without taking it.

use super::{read_index_identity, read_writer_lock_at_path, writer_pid_path, WriterLockInfo};
use std::path::Path;

/// The holder of `lock_file` in `project_root`'s default index folder: `read_writer_lock_at_path` on that
/// file, judged against the root-based index identity (`read_index_identity`).
pub fn read_writer_lock(project_root: &Path, lock_file: &str) -> Option<WriterLockInfo> {
    read_writer_lock_at_path(
        project_root,
        &writer_pid_path(project_root, lock_file),
        None,
        || read_index_identity(project_root),
    )
}
