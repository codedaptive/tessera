//! The detached server's wait for SIGTERM or SIGINT.
//!
//! Uses `unsafe` once: libc's `signal`, since std has no way to install a signal handler.

use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;

/// The signal that arrived; 0 while none has. A handler may only touch an atomic like this.
static RECEIVED: AtomicI32 = AtomicI32::new(0);

/// How often the wait looks at `RECEIVED`. A stop request is answered within it.
const POLL: Duration = Duration::from_millis(50);

extern "C" fn on_signal(signal: libc::c_int) {
    RECEIVED.store(signal, Ordering::SeqCst);
}

/// Blocks until this process receives SIGTERM (`daemon --stop`, a service manager) or SIGINT, and returns
/// the signal's name, as the fork's server stops on either. The handlers are installed on the first call and
/// replace the default action (immediate exit), so the caller can stop the server cleanly: remove its lock and
/// socket.
pub fn wait_for_stop_signal() -> &'static str {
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
            _ => std::thread::sleep(POLL),
        }
    }
}
