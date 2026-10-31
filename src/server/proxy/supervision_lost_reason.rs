//! The parent-pid watchdog's decision.

/// Why this process has lost the process it serves, or None while it has not, as the fork's
/// `supervisionLostReason` on POSIX: the parent dying reparents this process, so the current parent pid
/// differs from `original` (captured at startup); or the MCP host named past a launcher shim (`host`) is gone
/// (`is_alive`). A dead original parent with an unchanged parent pid is not checked: on POSIX that happens
/// only when a double-forked grandparent outlives the reparent, which is no proof of orphaning.
pub fn supervision_lost_reason(
    original: u32,
    current: u32,
    host: Option<u32>,
    is_alive: &dyn Fn(u32) -> bool,
) -> Option<String> {
    if current != original {
        return Some(format!("ppid {original} -> {current}"));
    }
    match host {
        Some(host) if !is_alive(host) => Some(format!("host pid {host} exited")),
        _ => None,
    }
}
