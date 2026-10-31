//! This process's parent pid.
//!
//! Uses `unsafe` once: libc's `getppid`, since std has no way to read the parent pid.

/// The pid of this process's parent now (`getppid`). On POSIX a process whose parent dies is re-parented, so
/// the value changes then: what the parent-pid watchdog compares.
pub fn current_parent_pid() -> u32 {
    // SAFETY: getppid takes no arguments, cannot fail and touches no memory of ours.
    let pid = unsafe { libc::getppid() };
    u32::try_from(pid).unwrap_or(0)
}
