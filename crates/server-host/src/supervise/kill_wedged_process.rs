//! Ending a wedged process.
//!
//! On unix uses `unsafe` twice: libc's `write` to stderr (std's stderr takes a lock a wedged thread may hold) and
//! libc's `kill` with SIGKILL, since std can only signal a process it spawned itself. Off unix it writes through
//! std's stderr and ends the process with `taskkill /F`.

use std::time::Duration;

/// Says on stderr that `pid` has been unresponsive for `stalled`, then kills it (SIGKILL on unix, `taskkill /F`
/// off unix), as the fork's watchdog child does: a wedged process cannot shut down cleanly, and a fresh one
/// starts on the next launch. On unix the note is written straight to file descriptor 2, without std's stderr
/// lock, which a wedged thread may hold.
pub fn kill_wedged_process(pid: u32, stalled: Duration) {
    let note = format!(
        "[CodeGraph] Unresponsive for ~{}s; killing the wedged process so a fresh one can start. Disable with \
         CODEGRAPH_NO_WATCHDOG=1.\n",
        stalled.as_secs()
    );
    #[cfg(unix)]
    {
        // SAFETY: writes `note.len()` bytes from a live buffer to fd 2; a failed write is ignored.
        unsafe { libc::write(2, note.as_ptr().cast(), note.len()) };
        if let Ok(pid) = libc::pid_t::try_from(pid) {
            // SAFETY: kill only sends a signal.
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
    // Off unix std's stderr carries the note (its lock is taken), and `taskkill /F` ends the process as the
    // fork's `process.kill(pid, 'SIGKILL')` does on Windows (TerminateProcess). Failures are ignored.
    #[cfg(not(unix))]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let _ = std::io::stderr().write_all(note.as_bytes());
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}
