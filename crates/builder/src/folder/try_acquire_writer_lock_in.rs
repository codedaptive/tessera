//! `try_acquire_writer_lock_in`: take a root's writer-lock file in a request's folder.

use std::io;
use std::path::Path;

use host_lock::writer::{
    read_index_identity_at_database, try_acquire_writer_lock, try_acquire_writer_lock_at_path_in,
    WriterAcquire,
};
use store::location::database_path_in;

use super::{lock_path_in, named_folder};

/// For the default folder, host_lock's `try_acquire_writer_lock`. For a named folder, host_lock's
/// `try_acquire_writer_lock_at_path_in` on that folder's lock file, its record stamped with, and a holder judged
/// (copied index, reused PID) against, that folder's database identity. An error when the folder cannot be created
/// or the lock cannot be written.
pub(crate) fn try_acquire_writer_lock_in(
    root: &Path,
    folder: Option<&str>,
    mode: &str,
    lock_file: &str,
) -> io::Result<WriterAcquire> {
    let Some(name) = named_folder(folder) else {
        return try_acquire_writer_lock(root, mode, lock_file);
    };
    let db = database_path_in(root, Some(name));
    try_acquire_writer_lock_at_path_in(
        root,
        &lock_path_in(root, folder, lock_file),
        mode,
        Some(name),
        || read_index_identity_at_database(&db),
    )
}
