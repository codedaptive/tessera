//! A bounded wait for a listener to have a connection to accept.
//!
//! Uses `unsafe` once: libc's `poll`, since std has no bounded wait for listener readiness.

use super::ACCEPT_RETRY;
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};

/// Recheck shutdown even when an unlinked socket prevents the stopper's wake connection, without busy waiting.
const STOP_POLL_MS: libc::c_int = 200;

/// Waits up to `STOP_POLL_MS` for `listener` to be readable. Returns true only when a connection is pending
/// and `stopping` is still clear after the wait. Timeouts and interrupted polls return false at once; other
/// poll errors pause for `ACCEPT_RETRY` before returning false.
pub fn listener_ready(listener: &impl AsRawFd, stopping: &AtomicBool) -> bool {
    let mut readiness = libc::pollfd {
        fd: listener.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: readiness is one initialized pollfd, and listener owns its live fd throughout the call.
    let ready = unsafe { libc::poll(&mut readiness, 1, STOP_POLL_MS) };
    if stopping.load(Ordering::SeqCst) {
        return false;
    }
    match ready {
        0 => false,
        -1 if std::io::Error::last_os_error().kind() == ErrorKind::Interrupted => false,
        n if n > 0 && readiness.revents & libc::POLLIN != 0 => true,
        _ => {
            std::thread::sleep(ACCEPT_RETRY);
            false
        }
    }
}
