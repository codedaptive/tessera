//! The server's accept loop.
//!
//! Uses `unsafe` once: libc's `poll`, since std has no bounded wait for listener readiness.

use super::{serve_connection, Accepting, ClientEntry};
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::time::Duration;

/// Pause after poll or accept errors so repeating failures cannot spin the server.
const ACCEPT_RETRY: Duration = Duration::from_millis(10);

/// Recheck shutdown even when an unlinked socket prevents the stopper's wake connection, without busy waiting.
const STOP_POLL_MS: libc::c_int = 200;

/// Polls for connections, checking `stopping` on every wake and after each nonblocking accept so shutdown
/// needs no connection when the socket is unlinked or readiness goes stale. The stopper's wake connection
/// lets the poll return promptly. Returns if the listener cannot be made nonblocking. Each accepted stream
/// is restored to blocking I/O before being served on its own thread (`serve_connection`) and kept in
/// `clients`, with its hello once read (for the dead-client sweep). Poll and accept errors pause before retry,
/// except interrupted polls and stale readiness; streams that cannot be made blocking are dropped.
pub fn accept_connections(listener: UnixListener, shared: Accepting) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    let mut next = 0u64;
    while !shared.stopping.load(Ordering::SeqCst) {
        if !listener_ready(&listener, &shared) {
            continue;
        }
        let Some(stream) = accept_stream(&listener, &shared) else {
            continue;
        };
        let Ok(handle) = stream.try_clone() else {
            continue;
        };
        next += 1;
        let id = next;
        let entry = ClientEntry {
            stream: handle,
            peers: None,
        };
        lock(&shared.clients).insert(id, entry);
        let (engine, clients) = (shared.engine.clone(), shared.clients.clone());
        let (hello, tools) = (shared.hello_line.clone(), shared.process_tools.clone());
        std::thread::spawn(move || {
            let known = |peers: Option<&_>| {
                if let Some(client) = lock(&clients).get_mut(&id) {
                    client.peers = peers.cloned();
                }
            };
            let _ = serve_connection(stream, engine, &hello, tools.as_deref(), &known);
            lock(&clients).remove(&id);
        });
    }
}

fn listener_ready(listener: &UnixListener, shared: &Accepting) -> bool {
    let mut readiness = libc::pollfd {
        fd: listener.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: readiness is one initialized pollfd, and listener owns its live fd throughout the call.
    let ready = unsafe { libc::poll(&mut readiness, 1, STOP_POLL_MS) };
    if shared.stopping.load(Ordering::SeqCst) {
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

fn accept_stream(listener: &UnixListener, shared: &Accepting) -> Option<UnixStream> {
    let stream = listener.accept();
    if shared.stopping.load(Ordering::SeqCst) {
        return None;
    }
    match stream {
        Ok((stream, _)) => {
            // macOS inherits O_NONBLOCK from the listener; serving requires blocking stream I/O.
            stream.set_nonblocking(false).ok()?;
            Some(stream)
        }
        Err(error) if error.kind() == ErrorKind::WouldBlock => None,
        Err(_) => {
            std::thread::sleep(ACCEPT_RETRY);
            None
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
