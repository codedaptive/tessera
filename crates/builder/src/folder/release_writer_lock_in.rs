//! `release_writer_lock_in`: let go of a root's writer-lock file in a request's folder.

use std::path::Path;

use host_lock::writer::{release_writer_lock, release_writer_lock_at_path};

use super::{lock_path_in, named_folder};

/// Removes `lock_file` of `root` in `folder` when its record is this process's: host_lock's
/// `release_writer_lock_at_path` on `lock_path_in` for a named folder, its `release_writer_lock` for the default one.
pub(crate) fn release_writer_lock_in(root: &Path, folder: Option<&str>, lock_file: &str) {
    match named_folder(folder) {
        Some(_) => release_writer_lock_at_path(&lock_path_in(root, folder, lock_file)),
        None => release_writer_lock(root, lock_file),
    }
}
