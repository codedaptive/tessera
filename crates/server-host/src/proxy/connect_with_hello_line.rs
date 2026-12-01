//! One attempt to reach the machine server at one socket, with a hello already serialized.

use super::{read_server_hello, ServerConnect};
use crate::daemon::is_older_release;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// Connects to `socket`, checks the server's hello names exactly `version`, and sends `hello_line` (one JSON
/// object, written as one line) before anything else. An older release is `OlderVersion`, any other version
/// `OtherVersion`; neither is sent the hello. `hello_timeout` bounds the wait for the server's hello. Prints
/// nothing: the caller says what an outcome means for its user.
pub fn connect_with_hello_line(
    socket: &Path,
    version: &str,
    hello_timeout: Duration,
    hello_line: &str,
) -> ServerConnect {
    let Ok(mut stream) = UnixStream::connect(socket) else {
        return ServerConnect::Unreachable;
    };
    let Some(server) = read_server_hello(&mut stream, hello_timeout) else {
        return ServerConnect::Unreachable;
    };
    if server.codegraph != version && is_older_release(&server.codegraph, version) {
        return ServerConnect::OlderVersion(server.codegraph);
    }
    if server.codegraph != version {
        return ServerConnect::OtherVersion(server.codegraph);
    }
    // A failed write is harmless: the server serves the session without a hello (and so without an anchor),
    // and the close that follows such a failure ends the caller's exchange anyway.
    let _ = writeln!(stream, "{hello_line}");
    ServerConnect::Connected(stream)
}
