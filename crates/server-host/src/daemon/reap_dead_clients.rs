//! Dropping clients whose processes died.

use super::{peer_is_dead, ClientEntry};
use std::collections::HashMap;
use std::net::Shutdown;
use std::sync::Mutex;

/// Closes and drops every client in `clients` whose hello named a process that is gone (`peer_is_dead`), as
/// the fork's `reapDeadClients`, and returns how many. Closing the connection ends its session. A client with
/// no hello is left to the socket's own close.
pub fn reap_dead_clients(
    clients: &Mutex<HashMap<u64, ClientEntry>>,
    is_alive: &dyn Fn(u32) -> bool,
) -> usize {
    let mut clients = clients.lock().unwrap_or_else(|e| e.into_inner());
    let dead: Vec<u64> = clients
        .iter()
        .filter(|(_, c)| c.peers.as_ref().is_some_and(|p| peer_is_dead(p, is_alive)))
        .map(|(id, _)| *id)
        .collect();
    for id in &dead {
        if let Some(client) = clients.remove(id) {
            let pid = client.peers.map_or(0, |p| p.pid);
            eprintln!(
                "[CodeGraph daemon] Reaping client with dead peer (pid {pid}); clients={}.",
                clients.len()
            );
            let _ = client.stream.shutdown(Shutdown::Both);
        }
    }
    dead.len()
}
