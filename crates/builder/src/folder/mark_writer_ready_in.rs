//! `mark_writer_ready_in`: mark this process's writer lock of a root in a request's folder caught up.

use std::io;
use std::path::Path;

use host_lock::writer::{
    mark_writer_ready, mark_writer_ready_at_path, read_index_identity_at_database, WRITER_LOCK_FILE,
};
use store::location::database_path_in;

use super::{lock_path_in, named_folder};

/// For the default folder, host_lock's `mark_writer_ready`. For a named folder, host_lock's
/// `mark_writer_ready_at_path` on that folder's `writer.pid`, its record judged (copied index, reused PID) against
/// that folder's database identity.
pub(crate) fn mark_writer_ready_in(root: &Path, folder: Option<&str>) -> io::Result<()> {
    let Some(name) = named_folder(folder) else {
        return mark_writer_ready(root);
    };
    mark_writer_ready_at_path(
        root,
        &lock_path_in(root, folder, WRITER_LOCK_FILE),
        Some(name),
        || read_index_identity_at_database(&database_path_in(root, Some(name))),
    )
}
