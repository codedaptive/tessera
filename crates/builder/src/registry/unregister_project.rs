//! Unregistering a root (fork 4fdda779 project-registry.ts:353-360).

use super::{record_lock_wait::LOCK_WAIT, record_path, with_record_lock};
use shared::git::canonical_path;
use std::io;
use std::path::Path;

/// Removes `root`'s record (by its canonical path) under the record lock; the root's files and index are left alone.
/// True when a record was removed, false when there was none; any other failure to remove it is returned.
pub fn unregister_project(state_dir: &Path, root: &Path) -> io::Result<bool> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        removal_outcome(std::fs::remove_file(record_path(state_dir, &canonical)))
    })
}

/// What removing a record file reports: true when it was removed, false when there was none (`NotFound`); any other
/// error is returned as it is.
pub(super) fn removal_outcome(removal: io::Result<()>) -> io::Result<bool> {
    match removal {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}
