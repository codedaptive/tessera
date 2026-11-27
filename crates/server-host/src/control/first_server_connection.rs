//! Finding the running server's socket for one request.

use crate::daemon::ServerPaths;
use crate::proxy::read_server_hello;
use crate::proxy::server_candidates;
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// The first of `paths`' candidate sockets, in order, that connects and sends the server's hello with protocol 1
/// within `hello_timeout`, its hello already read; a socket that refuses, or sends no such hello in time, is
/// passed over. None when no candidate does.
pub(super) fn first_server_connection(paths: &ServerPaths, hello_timeout: Duration) -> Option<UnixStream> {
    server_candidates(paths).into_iter().find_map(|socket| {
        let mut stream = UnixStream::connect(&socket).ok()?;
        let hello = read_server_hello(&mut stream, hello_timeout)?;
        (hello.protocol == 1).then_some(stream)
    })
}
