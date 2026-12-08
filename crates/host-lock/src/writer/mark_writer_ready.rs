//! Marking the writer caught up.

use super::{mark_writer_ready_at_path, read_index_identity, writer_pid_path, WRITER_LOCK_FILE};
use std::path::Path;

/// Marks this process's `writer.pid` in `project_root`'s default index folder ready:
/// `mark_writer_ready_at_path` on that file, judged against the root-based index identity.
pub fn mark_writer_ready(project_root: &Path) -> std::io::Result<()> {
    mark_writer_ready_at_path(
        project_root,
        &writer_pid_path(project_root, WRITER_LOCK_FILE),
        None,
        || read_index_identity(project_root),
    )
}
