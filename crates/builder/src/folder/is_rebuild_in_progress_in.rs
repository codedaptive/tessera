//! `is_rebuild_in_progress_in`: whether another process's rebuild holds a root's index in a request's folder.

use std::path::Path;

use host_lock::lockfile::is_process_alive;
use host_lock::writer::{is_rebuild_in_progress, REBUILD_LOCK_FILE};

use super::{named_folder, read_writer_lock_in};

/// For the default folder, host_lock's `is_rebuild_in_progress`. For a named folder, whether that folder's
/// `rebuild.pid` (`read_writer_lock_in`) names another live process, as host_lock judges its own.
pub(crate) fn is_rebuild_in_progress_in(root: &Path, folder: Option<&str>) -> bool {
    if named_folder(folder).is_none() {
        return is_rebuild_in_progress(root);
    }
    read_writer_lock_in(root, folder, REBUILD_LOCK_FILE)
        .is_some_and(|lock| lock.pid != std::process::id() && is_process_alive(lock.pid))
}
