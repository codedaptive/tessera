//! Scope a controlled probe failure to one creation-owned fixture, without environment switches.
use std::path::Path;

use super::guard_registry;

pub fn guard_probe_inject(root: &Path, errno: Option<i32>) {
    guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(root.to_path_buf())
        .or_default()
        .probe_errno = Some(errno);
}
