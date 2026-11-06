//! Pids for tests: one that is surely dead. Copied from src/server/test_pids.rs (shared with src/shared/git); the server lane repoints to this one.

use std::process::Command;

/// The pid of a child that has exited and been reaped: no process has it (until the OS reuses it, which a
/// test's few milliseconds do not reach).
pub fn dead_pid() -> u32 {
    let mut child = Command::new("true").spawn().expect("spawn true");
    let pid = child.id();
    child.wait().expect("wait for true");
    pid
}
