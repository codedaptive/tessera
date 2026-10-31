//! The server's accept loop.

use super::{serve_connection, Accepting};
use std::os::unix::net::UnixListener;
use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::time::Duration;

/// Pause after a failed accept; short against a client's connect, long enough not to spin on a repeating error.
const ACCEPT_RETRY: Duration = Duration::from_millis(10);

/// Accepts connections on `listener` until `stopping` is set (the stopper then connects once to wake the
/// blocked accept), serving each on a thread of its own (`serve_connection`) and keeping it in `clients`
/// while it is served. A failed accept is skipped after a short pause: one bad connection must not end the
/// server, and an error that repeats (out of file descriptors) must not spin it.
pub fn accept_connections(listener: UnixListener, shared: Accepting) {
    let mut next = 0u64;
    for stream in listener.incoming() {
        if shared.stopping.load(Ordering::SeqCst) {
            return;
        }
        let Ok(stream) = stream else {
            std::thread::sleep(ACCEPT_RETRY);
            continue;
        };
        let Ok(handle) = stream.try_clone() else {
            continue;
        };
        next += 1;
        let id = next;
        lock(&shared.clients).insert(id, handle);
        let (engine, clients) = (shared.engine.clone(), shared.clients.clone());
        let (hello, tools) = (shared.hello_line.clone(), shared.process_tools.clone());
        std::thread::spawn(move || {
            let _ = serve_connection(stream, engine, &hello, tools.as_deref());
            lock(&clients).remove(&id);
        });
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
