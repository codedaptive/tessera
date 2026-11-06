//! Whether an index rebuild owns a project.

use super::{read_writer_lock, REBUILD_LOCK_FILE};
use crate::server::lockfile::is_process_alive;
use std::path::Path;

/// Whether another live process holds `rebuild.pid` of `project_root`, as the fork's `isRebuildInProgress`: the
/// rebuild takes it before asking the server to let go of the project, so a tool call in the gap must not
/// reopen the index. A foreign record (another project's, or a killed rebuild's pid since reused) is no
/// rebuild.
pub fn is_rebuild_in_progress(project_root: &Path) -> bool {
    read_writer_lock(project_root, REBUILD_LOCK_FILE)
        .is_some_and(|lock| lock.pid != std::process::id() && is_process_alive(lock.pid))
}
