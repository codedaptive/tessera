//! Whether an index rebuild owns a project.

use super::{
    is_rebuild_in_progress_at_path, read_index_identity, writer_pid_path, REBUILD_LOCK_FILE,
};
use std::path::Path;

/// Whether another live process holds `rebuild.pid` in `project_root`'s default index folder:
/// `is_rebuild_in_progress_at_path` on that file, judged against the root-based index identity.
pub fn is_rebuild_in_progress(project_root: &Path) -> bool {
    is_rebuild_in_progress_at_path(
        project_root,
        &writer_pid_path(project_root, REBUILD_LOCK_FILE),
        None,
        || read_index_identity(project_root),
    )
}
