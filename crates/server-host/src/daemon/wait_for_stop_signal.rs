//! The detached server's wait for SIGTERM, SIGINT or a requested shutdown.
//!
//! Uses `unsafe` once: libc's `signal`, since std has no way to install a signal handler.

use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;

/// The signal that arrived; 0 while none has. A handler may only touch an atomic like this.
static RECEIVED: AtomicI32 = AtomicI32::new(0);

/// How often the wait looks for a signal or requested stop.
const POLL: Duration = Duration::from_millis(50);

extern "C" fn on_signal(signal: libc::c_int) {
    RECEIVED.store(signal, Ordering::SeqCst);
}

/// Blocks until SIGTERM, SIGINT or `requested` supplies a stop reason, returning that name or reason.
/// The handlers replace immediate exit so the caller can remove the server's lock and socket cleanly.
pub fn wait_for_stop_signal(requested: &dyn Fn() -> Option<&'static str>) -> &'static str {
    let handler = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
    // SAFETY: `on_signal` only stores to an atomic, which is async-signal-safe.
    unsafe {
        libc::signal(libc::SIGTERM, handler);
        libc::signal(libc::SIGINT, handler);
    }
    loop {
        match RECEIVED.load(Ordering::SeqCst) {
            libc::SIGTERM => return "SIGTERM",
            libc::SIGINT => return "SIGINT",
            _ => {}
        }
        if let Some(reason) = requested() {
            return reason;
        }
        std::thread::sleep(POLL);
    }
}
