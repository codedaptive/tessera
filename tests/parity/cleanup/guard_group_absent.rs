//! A non-signalling group probe, bounded by the caller's fixture observation deadline.
use std::process::{Child, Command};
use std::time::Instant;

use super::guard_command;

pub fn guard_group_absent(
    commands: &mut Vec<Child>,
    pid: u32,
    deadline: Instant,
) -> Result<bool, String> {
    let status = guard_command(
        commands,
        Command::new("/bin/sh").args(["-c", "kill -0 -- \"-$1\"", "sh", &pid.to_string()]),
        deadline,
    )?;
    match status.code() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(format!("group {pid} absence probe failed: {status}")),
    }
}
