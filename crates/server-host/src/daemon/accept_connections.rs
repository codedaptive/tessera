//! The server's accept loop.

use super::{
    listener_ready, lock_ignoring_poison, serve_connection, Accepting, ClientEntry, ACCEPT_RETRY,
};
use crate::local_ipc::{LocalListener, LocalStream};
use std::io::ErrorKind;
use std::sync::atomic::Ordering;

/// Polls for connections, checking `stopping` on every wake and after each nonblocking accept so shutdown
/// needs no connection when the socket is unlinked or readiness goes stale. The stopper's wake connection
/// lets the poll return promptly. Returns if the listener cannot be made nonblocking. Each accepted stream
/// is restored to blocking I/O before being served on its own thread (`serve_connection`) and kept in
/// `clients`, with its hello once read (for the dead-client sweep). Poll and accept errors pause before retry,
/// except interrupted polls and stale readiness; streams that cannot be made blocking are dropped.
pub fn accept_connections(listener: LocalListener, shared: Accepting) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    let mut next = 0u64;
    while !shared.stopping.load(Ordering::SeqCst) {
        if !listener_ready(&listener, &shared.stopping) {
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
        lock_ignoring_poison(&shared.clients).insert(id, entry);
        let (engine, clients) = (shared.engine.clone(), shared.clients.clone());
        let (hello, tools) = (shared.hello_line.clone(), shared.process_tools.clone());
        std::thread::spawn(move || {
            let known = |peers: Option<&_>| {
                if let Some(client) = lock_ignoring_poison(&clients).get_mut(&id) {
                    client.peers = peers.cloned();
                }
            };
            let _ = serve_connection(stream, engine, &hello, tools.as_deref(), &known);
            lock_ignoring_poison(&clients).remove(&id);
        });
    }
}

fn accept_stream(listener: &LocalListener, shared: &Accepting) -> Option<LocalStream> {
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
