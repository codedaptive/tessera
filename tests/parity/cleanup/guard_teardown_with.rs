//! The shared observation/retention boundary. An unproved stop keeps handles and resources, including during unwind.
//! `script` selects logical deadline points and probe steps for one call; the physical deadline still applies.
//! None uses the real clock and the fixture's probe backend (kernel by default, or a controlled errno).
use std::io::Write;
use std::path::Path;

use super::{guard_registry, guard_stop, GuardEvent, GuardObservationController, GuardReport};

pub fn guard_teardown_with(
    root: &Path,
    remove: bool,
    script: Option<&mut GuardObservationController>,
) -> GuardReport {
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures.entry(root.to_path_buf()).or_default();
    let result = guard_stop(fixture, script).and_then(|()| {
        if remove {
            fixture.events.push(GuardEvent::PreDelete(
                root.to_path_buf(),
                fixture.completed.clone(),
            ));
            // Publish the facts before attempting removal, not merely a claim after removing the root.
            if let Some(audit) = &fixture.audit {
                *audit.lock().unwrap_or_else(|e| e.into_inner()) = fixture.events.clone();
            }
            match std::fs::remove_dir_all(root) {
                Ok(()) => fixture.events.push(GuardEvent::Deleted(root.to_path_buf())),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("cannot remove fixture: {e}")),
            }
        }
        Ok(())
    });
    let diagnostic = result.err().map(|why| {
        let text = format!("retained fixture {}: {why}", root.display());
        fixture
            .events
            .push(GuardEvent::Retained(root.to_path_buf(), text.clone()));
        // Drop must neither panic nor replace a panic already unwinding. Keep a path-bearing diagnostic instead.
        let _ = writeln!(std::io::stderr().lock(), "{text}");
        text
    });
    let report = GuardReport {
        events: fixture.events.clone(),
        diagnostic,
    };
    if let Some(audit) = &fixture.audit {
        *audit.lock().unwrap_or_else(|e| e.into_inner()) = report.events.clone();
    }
    // Observation-only success and later failures retain completed proof, not reaped signal-capable handles.
    if report.diagnostic.is_none() && remove {
        fixtures.remove(root);
    }
    report
}
