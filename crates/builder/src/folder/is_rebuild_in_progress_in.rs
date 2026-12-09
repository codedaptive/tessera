//! `is_rebuild_in_progress_in`: whether another process's rebuild holds a root's index in a request's folder.

use std::path::Path;

use host_lock::writer::{
    is_rebuild_in_progress, is_rebuild_in_progress_at_path, read_index_identity_at_database,
    REBUILD_LOCK_FILE,
};
use store::location::database_path_in;

use super::{lock_path_in, named_folder};

/// For the default folder, host_lock's `is_rebuild_in_progress`. For a named folder, host_lock's
/// `is_rebuild_in_progress_at_path` on that folder's `rebuild.pid`, its record judged (copied index, reused PID)
/// against that folder's database identity.
pub(crate) fn is_rebuild_in_progress_in(root: &Path, folder: Option<&str>) -> bool {
    let Some(name) = named_folder(folder) else {
        return is_rebuild_in_progress(root);
    };
    is_rebuild_in_progress_at_path(
        root,
        &lock_path_in(root, folder, REBUILD_LOCK_FILE),
        Some(name),
        || read_index_identity_at_database(&database_path_in(root, Some(name))),
    )
}
