//! Proving a server lock by its socket hello.

use crate::server::daemon::ServerLock;
use crate::server::proxy::read_server_hello;
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// Whether the socket `lock` names answers with a hello naming `lock`'s pid and version, as the fork's
/// `probeServerIdentity`: the proof that a live pid is this lock's server and not a process that reused the
/// pid. `timeout` bounds the wait for the hello. The connection is dropped after the hello.
pub fn probe_server_identity(lock: &ServerLock, timeout: Duration) -> bool {
    let Ok(mut stream) = UnixStream::connect(&lock.socket_path) else {
        return false;
    };
    read_server_hello(&mut stream, timeout)
        .is_some_and(|hello| hello.pid == lock.pid && hello.codegraph == lock.version)
}
