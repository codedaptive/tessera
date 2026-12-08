//! `read_writer_lock_in`: the holder of a root's writer-lock file in a request's folder, without taking it.
//!
//! For a named folder only the root in the record is checked: host_lock's copied-index check against a given index
//! identity (`is_foreign_lock_record_with_identity`) is crate-private, and its public `decode_writer_lock` with a root
//! would judge the record against the default folder's database, not this folder's.

use std::path::Path;

use host_lock::writer::{decode_writer_lock, read_writer_lock, WriterLockInfo};

use super::{lock_path_in, named_folder};

/// For the default folder, host_lock's `read_writer_lock`. For a named folder, the record at `lock_path_in`; None
/// when there is none, it cannot be read, or it names a root other than this canonical root (an unresolved root
/// kept as written). A record with no root is kept: pid liveness alone judges it.
pub fn read_writer_lock_in(root: &Path, folder: Option<&str>, lock_file: &str) -> Option<WriterLockInfo> {
    if named_folder(folder).is_none() {
        return read_writer_lock(root, lock_file);
    }
    let raw = std::fs::read_to_string(lock_path_in(root, folder, lock_file)).ok()?;
    let here = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    decode_writer_lock(&raw, None).filter(|record| {
        record.root.as_deref().filter(|recorded| !recorded.is_empty()).is_none_or(|recorded| Path::new(recorded) == here)
    })
}
