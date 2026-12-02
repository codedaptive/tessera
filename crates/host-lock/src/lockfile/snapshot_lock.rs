//! Reading a lock once.

use super::LockSnapshot;
use std::fs::Metadata;
use std::io::{ErrorKind, Read};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The lock at `path` as one `LockSnapshot` (bytes and file identity through the same handle), None when there
/// is no lock. Off unix the identity is `0:0`, so two snapshots compare by their bytes alone. Any other
/// failure (a directory, no permission) is an error, and callers fail closed on it: a lock that cannot be
/// read is never judged stale.
pub fn snapshot_lock(path: &Path) -> std::io::Result<Option<LockSnapshot>> {
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let (dev, ino) = file_identity(&file.metadata()?);
    let mut raw = String::new();
    file.read_to_string(&mut raw)?;
    Ok(Some(LockSnapshot { raw, dev, ino }))
}

#[cfg(unix)]
fn file_identity(meta: &Metadata) -> (u64, u64) {
    (meta.dev(), meta.ino())
}

/// No file identity off unix, as the fork's lock takeover reads none on win32.
#[cfg(not(unix))]
fn file_identity(_meta: &Metadata) -> (u64, u64) {
    (0, 0)
}
