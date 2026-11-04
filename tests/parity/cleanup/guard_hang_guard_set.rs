//! Override only the fixture's 60 s kernel-exit guard. Wait at most 20 s for teardown, then diagnose without mutation.
use std::path::Path;
use std::time::Duration;

use super::guard_registry_ready;

pub fn guard_hang_guard_set(root: &Path, guard: Duration) {
    let Ok(mut fixtures) = guard_registry_ready(root) else {
        return;
    };
    fixtures.entry(root.to_path_buf()).or_default().hang_guard = Some(guard);
}
