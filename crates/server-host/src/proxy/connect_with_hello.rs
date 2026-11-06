//! One attempt to reach the machine server at one socket.

use super::{read_server_hello, ServerConnect};
use crate::daemon::is_older_release;
use crate::daemon::ClientHello;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// Connects to `socket`, checks the server's hello names exactly `version`, and sends `hello` (the client
/// hello: pids, launch directory, focus, raw allowlist) before anything else, as the fork's
/// `connectWithHello`. A session is never piped through a server of another version: an older release is
/// `OlderVersion` (the launcher replaces it and says what it did), any other is `OtherVersion`, reported on
/// stderr, and the session is served in-process. `hello_timeout` bounds the wait for the server's hello.
pub fn connect_with_hello(
    socket: &Path,
    version: &str,
    hello_timeout: Duration,
    hello: &ClientHello,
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
        eprintln!(
            "[CodeGraph MCP] Found a server on {} but version ({}) differs from ours ({version}); serving this \
             session in-process.",
            socket.display(),
            server.codegraph
        );
        return ServerConnect::OtherVersion(server.codegraph);
    }
    let line = serde_json::to_string(hello).unwrap_or_default();
    // A failed write is harmless: the server serves the session without a hello (and so without an anchor),
    // and the close that follows such a failure sends the proxy in-process anyway.
    let _ = writeln!(stream, "{line}");
    ServerConnect::Connected(stream)
}
