//! The shared observation/retention boundary. An unproved stop keeps handles and resources, including during unwind.
use std::io::Write;
use std::path::Path;

use super::{guard_registry, guard_stop, GuardEvent, GuardReport};

pub fn guard_teardown(root: &Path, remove: bool) -> GuardReport {
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures.entry(root.to_path_buf()).or_default();
    let result = guard_stop(fixture).and_then(|()| {
        if remove {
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
    if report.diagnostic.is_none() {
        fixture.processes.clear();
        if remove {
            fixtures.remove(root);
        }
    }
    report
}
