//! The detached server's wait for SIGTERM, SIGINT or a requested shutdown.
//!
//! Uses `unsafe` for libc's `signal`: std cannot install handlers or restore default signal actions.

use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;

/// The signal that arrived; 0 while none has. Atomic stores are async-signal-safe.
static RECEIVED: AtomicI32 = AtomicI32::new(0);

/// How often the wait looks for a signal or requested stop.
const POLL: Duration = Duration::from_millis(50);

fn restore_defaults() {
    // SAFETY: `signal` is async-signal-safe, including when called from `on_signal`.
    unsafe {
        libc::signal(libc::SIGTERM, libc::SIG_DFL);
        libc::signal(libc::SIGINT, libc::SIG_DFL);
    }
}

extern "C" fn on_signal(signal: libc::c_int) {
    RECEIVED.store(signal, Ordering::SeqCst);
    // Restore both actions promptly so a repeat during shutdown can terminate the process.
    restore_defaults();
}

/// Blocks until SIGTERM, SIGINT or `requested` supplies a stop reason, returning that name or reason.
/// The handler records a signal and restores both defaults; they are also restored before return.
/// Once restored, another SIGTERM or SIGINT during shutdown terminates the process.
pub fn wait_for_stop_signal(requested: &dyn Fn() -> Option<&'static str>) -> &'static str {
    let handler = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
    // SAFETY: `on_signal` only stores to an atomic and calls `signal`, both async-signal-safe.
    unsafe {
        libc::signal(libc::SIGTERM, handler);
        libc::signal(libc::SIGINT, handler);
    }
    let reason = loop {
        match RECEIVED.load(Ordering::SeqCst) {
            libc::SIGTERM => break "SIGTERM",
            libc::SIGINT => break "SIGINT",
            _ => {}
        }
        if let Some(reason) = requested() {
            break reason;
        }
        std::thread::sleep(POLL);
    };
    restore_defaults();
    reason
}
