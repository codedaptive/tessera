//! Reading a lock once.

use super::LockSnapshot;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The lock at `path` as one `LockSnapshot` (bytes and file identity through the same handle), None when there
/// is no lock. Any other failure (a directory, no permission) is an error, and callers fail closed on it: a
/// lock that cannot be read is never judged stale.
pub fn snapshot_lock(path: &Path) -> std::io::Result<Option<LockSnapshot>> {
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let meta = file.metadata()?;
    let mut raw = String::new();
    file.read_to_string(&mut raw)?;
    Ok(Some(LockSnapshot {
        raw,
        dev: meta.dev(),
        ino: meta.ino(),
    }))
}
