//! Removing one root's record and then its layer record (fork 4fdda779 project-registry.ts:342-360).
//! Proved by unregister_project_tests.rs, settle_project_if_unchanged_tests.rs and the teardown integration tests.

use super::{record_path, removal_outcome::removal_outcome, store_layer::store_layer};
use std::io;
use std::path::Path;

/// Removes `canonical_root`'s record file, then its layer record; the caller holds the record lock. The record goes
/// first so a failure between the two leaves the layer file in place, and `copy_in_applies` refusing. True when a
/// record was removed, false when there was none (a missing layer record is fine either way); any other failure to
/// remove either is returned.
pub(super) fn remove_record_and_layer(state_dir: &Path, canonical_root: &str) -> io::Result<bool> {
    let removed = removal_outcome(std::fs::remove_file(record_path(state_dir, canonical_root)))?;
    store_layer(state_dir, canonical_root, None)?;
    Ok(removed)
}
