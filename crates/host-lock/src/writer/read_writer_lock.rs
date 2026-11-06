//! Reading a writer lock without taking it.

use super::{decode_writer_lock, writer_pid_path, WriterLockInfo};
use std::path::Path;

/// The holder of `lock_file` of `project_root`, None when there is none, its record cannot be read, or it is
/// foreign (`is_foreign_lock_record`), as the fork's `readWriterLock`.
pub fn read_writer_lock(project_root: &Path, lock_file: &str) -> Option<WriterLockInfo> {
    let raw = std::fs::read_to_string(writer_pid_path(project_root, lock_file)).ok()?;
    decode_writer_lock(&raw, Some(project_root))
}
