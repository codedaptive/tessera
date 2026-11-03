//! Release only a regression's own retained fixture, using its original Child handles, after recording its evidence.
use std::path::Path;

use super::{guard_registry, guard_teardown, GuardSignal};

pub fn guard_force_stop(root: &Path) {
    {
        let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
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
