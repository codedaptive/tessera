//! Wait while a root is busy off the lock (teardown or collection); expiry reports retention without mutation.
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::MutexGuard;
use std::time::{Duration, Instant};

use super::{guard_registry, GuardFixture};

pub fn guard_registry_ready(
    root: &Path,
) -> Result<MutexGuard<'static, BTreeMap<PathBuf, GuardFixture>>, String> {
    // Registry mutations have no production budget: this is only a fixture deadlock hang guard.
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
        if !fixtures
            .get(root)
            .is_some_and(|fixture| fixture.in_teardown)
        {
            return Ok(fixtures);
        }
        drop(fixtures);
        if Instant::now() >= deadline {
            let diagnostic = format!(
                "retained fixture {}: busy off the lock (teardown or collection) after 20 s hang guard",
                root.display()
            );
            // Best effort: a diagnostic write failure must not replace the retention error.
            let _ = writeln!(std::io::stderr().lock(), "{diagnostic}");
            return Err(diagnostic);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
