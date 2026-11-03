//! Controlled signal/identity inputs to the shared fixture boundary, not a separate teardown algorithm.
use std::path::Path;

use super::{guard_registry, guard_teardown, GuardReport, GuardSignal};

pub fn guard_replay(root: &Path, signal: GuardSignal, unowned: &[u32]) -> GuardReport {
    {
        let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
        let fixture = fixtures.entry(root.to_path_buf()).or_default();
        fixture.signal = signal;
        fixture.unowned = unowned.to_vec();
    }
    guard_teardown(root, true)
}
