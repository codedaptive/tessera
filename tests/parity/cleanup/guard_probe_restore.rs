//! Restore OS observation without replacing ownership; wait at most 20 s for teardown, then diagnose and return.
use std::path::Path;

use super::guard_registry_ready;

pub fn guard_probe_restore(root: &Path) {
    let Ok(mut fixtures) = guard_registry_ready(root) else {
        return;
    };
    if let Some(fixture) = fixtures.get_mut(root) {
        fixture.probe_errno = None;
    }
}
