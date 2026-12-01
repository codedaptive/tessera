//! Unregistering a root (fork 4fdda779 project-registry.ts:353-360).

use super::{record_lock_wait::LOCK_WAIT, remove_record_and_layer::remove_record_and_layer, with_record_lock};
use shared::git::canonical_path;
use std::io;
use std::path::Path;

/// Removes `root`'s record and then its layer record (by its canonical path) under the record lock; the root's files
/// and index are left alone. The record goes first so a failure between the two leaves the layer file in place, and
/// `copy_in_applies` refusing. True when a record was removed, false when there was none (a missing layer record is
/// fine either way); any other failure to remove either is returned.
pub fn unregister_project(state_dir: &Path, root: &Path) -> io::Result<bool> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || remove_record_and_layer(state_dir, &canonical))
}
