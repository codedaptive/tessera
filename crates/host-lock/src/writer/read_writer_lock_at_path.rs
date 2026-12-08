//! Reading a writer lock at an exact path without taking it.

use super::{
    decode_writer_lock, is_foreign_lock_record_with_identity, IndexIdentity, WriterLockInfo,
};
use std::path::Path;

/// The holder recorded at `lock_path`, as the fork's `readWriterLock`: None when the file is missing,
/// unreadable or undecodable, or when its record is foreign to `project_root` judged against `identity`
/// (`is_foreign_lock_record_with_identity`: a reused PID, or a copied index).
/// The copied-index exemption probes the recorded root's default `.codegraph` folder and database
/// (`is_foreign_lock_record_with_identity`), not a named folder.
pub fn read_writer_lock_at_path(
    project_root: &Path,
    lock_path: &Path,
    identity: impl FnOnce() -> Option<IndexIdentity>,
) -> Option<WriterLockInfo> {
    let raw = std::fs::read_to_string(lock_path).ok()?;
    let record = decode_writer_lock(&raw, None)?;
    (!is_foreign_lock_record_with_identity(&record, project_root, identity)).then_some(record)
}
