//! `read_writer_lock_in`: the holder of a root's writer-lock file in a request's folder, without taking it.

use std::path::Path;

use host_lock::writer::{
    read_index_identity_at_database, read_writer_lock, read_writer_lock_at_path, WriterLockInfo,
};
use store::location::database_path_in;

use super::{lock_path_in, named_folder};

/// For the default folder, host_lock's `read_writer_lock`. For a named folder, host_lock's `read_writer_lock_at_path`
/// on that folder's lock file, a record judged foreign (copied index, reused PID) against that folder's database
/// identity read as None.
pub fn read_writer_lock_in(
    root: &Path,
    folder: Option<&str>,
    lock_file: &str,
) -> Option<WriterLockInfo> {
    let Some(name) = named_folder(folder) else {
        return read_writer_lock(root, lock_file);
    };
    read_writer_lock_at_path(
        root,
        &lock_path_in(root, folder, lock_file),
        Some(name),
        || read_index_identity_at_database(&database_path_in(root, Some(name))),
    )
}
