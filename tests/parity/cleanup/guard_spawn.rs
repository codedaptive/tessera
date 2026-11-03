//! Registers ownership at creation, before a second spawn or any fallible setup can run.
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

use super::{guard_registry, GuardProcess};

pub fn guard_spawn(root: &Path, command: &mut Command) -> io::Result<u32> {
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures.entry(root.to_path_buf()).or_default();
    // Reserve before spawn: inserting the returned Child cannot allocate or leave a registration gap.
    fixture.processes.reserve(1);
    let child = command.process_group(0).spawn()?;
    let pid = child.id();
    fixture.processes.push(GuardProcess {
        child,
        expected: pid,
        status: None,
    });
    Ok(pid)
}
