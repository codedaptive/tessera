//! Whether a client's processes are gone.

use super::ClientPeers;

/// True when the client's proxy process (`pid`) or its host (`host_pid`, when known) is gone, as the fork's
/// `peerIsDead`: the server can then drop a client whose connection never signalled its close.
pub fn peer_is_dead(peers: &ClientPeers, is_alive: &dyn Fn(u32) -> bool) -> bool {
    !is_alive(peers.pid) || peers.host_pid.is_some_and(|host| !is_alive(host))
}
