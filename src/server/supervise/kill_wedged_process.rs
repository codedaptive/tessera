//! Ending a wedged process.
//!
//! Uses `unsafe` twice: libc's `write` to stderr (std's stderr takes a lock a wedged thread may hold) and libc's
//! `kill` with SIGKILL, since std can only signal a process it spawned itself.

use std::time::Duration;

/// Says on stderr that `pid` has been unresponsive for `stalled`, then kills it with SIGKILL, as the fork's
/// watchdog child does: a wedged process cannot shut down cleanly, and a fresh one starts on the next launch.
/// The note is written straight to file descriptor 2, without std's stderr lock, which a wedged thread may hold.
pub fn kill_wedged_process(pid: u32, stalled: Duration) {
    let note = format!(
        "[CodeGraph] Unresponsive for ~{}s; killing the wedged process so a fresh one can start. Disable with \
         CODEGRAPH_NO_WATCHDOG=1.\n",
        stalled.as_secs()
    );
    // SAFETY: writes `note.len()` bytes from a live buffer to fd 2; a failed write is ignored.
    unsafe { libc::write(2, note.as_ptr().cast(), note.len()) };
    if let Ok(pid) = libc::pid_t::try_from(pid) {
        // SAFETY: kill only sends a signal.
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }
}
