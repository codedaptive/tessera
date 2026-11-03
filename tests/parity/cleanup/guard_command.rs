//! Bounded signal/probe commands, themselves owned before polling and retained if they cannot be reaped.
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use super::guard_reap_commands;

pub fn guard_command(
    commands: &mut Vec<Child>,
    command: &mut Command,
    deadline: Instant,
) -> Result<ExitStatus, String> {
    commands.reserve(1);
    commands.push(
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("cannot start fixture signal/probe: {e}"))?,
    );
    let index = commands.len() - 1;
    loop {
        match commands[index].try_wait() {
            Ok(Some(status)) => {
                commands.remove(index);
                return Ok(status);
            }
            Err(e) => return Err(format!("cannot observe fixture signal/probe: {e}")),
            Ok(None) if Instant::now() >= deadline => break,
            Ok(None) => std::thread::sleep(Duration::from_millis(2)),
        }
    }
    // Give killed inspection children their own short reap allowance, without an unbounded wait().
    guard_reap_commands(commands, Instant::now() + Duration::from_millis(100))?;
    Err("fixture signal/probe exceeded its observation deadline".to_string())
}
