//! `take_root_lock`: take one writer-lock file of a root for this call.

use std::path::Path;

use host_lock::writer::WriterAcquire;

use crate::folder::try_acquire_writer_lock_in;

/// Whether this call now holds `lock_file` of `root` in `folder` (`try_acquire_writer_lock_in`), its record carrying
/// `mode`.
pub(super) fn take_root_lock(root: &Path, folder: Option<&str>, mode: &str, lock_file: &str) -> bool {
    matches!(
        try_acquire_writer_lock_in(root, folder, mode, lock_file),
        Ok(WriterAcquire::Acquired { .. })
    )
}
