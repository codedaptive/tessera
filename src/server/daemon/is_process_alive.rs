//! Whether a process exists.
//!
//! Uses `unsafe` once: libc's `kill` with signal 0, since std has no way to probe a pid it did not spawn.

/// True when a process with `pid` exists, as the fork's `isProcessAlive`: signal 0 probes without sending
/// anything, and a refusal for lack of permission still means the process is there. A pid of 0 is never a
/// live one (signal 0 to it would probe this process's group).
pub fn is_process_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if pid <= 0 {
        return false;
    }
    // SAFETY: kill with signal 0 performs only the existence and permission check; it sends no signal.
    let rc = unsafe { libc::kill(pid, 0) };
    rc == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}
