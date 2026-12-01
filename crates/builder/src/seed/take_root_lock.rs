//! `take_root_lock`: take one writer-lock file of a root for this call.

use std::path::Path;

use host_lock::writer::{try_acquire_writer_lock, WriterAcquire};

/// Whether this call now holds `lock_file` of `root`, its record carrying `mode`.
pub(super) fn take_root_lock(root: &Path, mode: &str, lock_file: &str) -> bool {
    matches!(
        try_acquire_writer_lock(root, mode, lock_file),
        Ok(WriterAcquire::Acquired { .. })
    )
}
