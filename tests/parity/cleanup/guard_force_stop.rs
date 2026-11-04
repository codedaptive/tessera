//! Release only a regression's own retained fixture, using its original Child handles, after recording its evidence.
use std::path::Path;

use super::{guard_registry_ready, guard_teardown, GuardSignal};

pub fn guard_force_stop(root: &Path) {
    {
        // Wait boundedly (20 s) for a local teardown owner; expiry diagnoses and leaves its handles untouched.
        let Ok(mut fixtures) = guard_registry_ready(root) else {
            return;
        };
        let fixture = fixtures.entry(root.to_path_buf()).or_default();
        fixture.signal = GuardSignal::Kill;
        fixture.unowned.clear();
        for process in &mut fixture.processes {
            process.expected = process.child.id();
        }
    }
    let report = guard_teardown(root, true);
    assert!(report.diagnostic.is_none(), "{report:?}");
}
