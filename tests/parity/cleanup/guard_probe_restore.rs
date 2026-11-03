//! Restore real OS observation for a retained fixture without creating a new ownership record.
use std::path::Path;

use super::guard_registry;

pub fn guard_probe_restore(root: &Path) {
    if let Some(fixture) = guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_mut(root)
    {
        fixture.probe_errno = None;
    }
}
