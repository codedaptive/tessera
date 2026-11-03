//! An unreaped creation handle authorizes group signalling; exit proof requires a reaped leader and an absent group.
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use super::{guard_command, guard_group_absent, GuardEvent, GuardProcess, GuardSignal};

pub fn guard_observe(
    process: &mut GuardProcess,
    commands: &mut Vec<Child>,
    signal: GuardSignal,
    events: &mut Vec<GuardEvent>,
    deadline: Instant,
) -> Result<(), String> {
    let pid = process.child.id();
    // No try_wait precedes this signal: even an exited leader still reserves its creation PID.
    // Descendants inherit the group made at spawn; a pid file never grants this authority.
    if process.status.is_none() {
        events.push(GuardEvent::Signal(pid));
        if matches!(signal, GuardSignal::Kill) {
            guard_command(
                commands,
                Command::new("/bin/sh").args([
                    "-c",
                    "kill -KILL -- \"-$1\"",
                    "sh",
                    &pid.to_string(),
                ]),
                deadline,
            )?;
        }
    }
    loop {
        if process.status.is_none() {
            process.status = process
                .child
                .try_wait()
                .map_err(|e| format!("cannot reap owned pid {pid}: {e}"))?;
        }
        // Once reaped, never signal that numeric group again. A reused group can only cause retention.
        if process.status.is_some() && guard_group_absent(commands, pid, deadline)? {
            events.push(GuardEvent::GroupExited(pid));
            events.push(GuardEvent::ExitProved(pid));
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("exit is unproved for owned pid/group {pid}"));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
