//! One attempt to reach the machine server at one socket.

use super::other_version_notice::other_version_notice;
use super::{connect_with_hello_line, ServerConnect};
use crate::daemon::ClientHello;
use std::path::Path;
use std::time::Duration;

/// Connects to `socket`, checks the server's hello names exactly `version`, and sends `hello` (the client
/// hello: pids, launch directory, focus, raw allowlist) before anything else, as the fork's
/// `connectWithHello` (`connect_with_hello_line` with `hello` serialized). A session is never piped through a
/// server of another version: an older release is `OlderVersion` (the launcher replaces it and says what it
/// did), any other is `OtherVersion`, reported on stderr, and the session is served in-process.
/// `hello_timeout` bounds the wait for the server's hello.
pub fn connect_with_hello(
    socket: &Path,
    version: &str,
    hello_timeout: Duration,
    hello: &ClientHello,
) -> ServerConnect {
    let line = serde_json::to_string(hello).unwrap_or_default();
    let outcome = connect_with_hello_line(socket, version, hello_timeout, &line);
    if let ServerConnect::OtherVersion(theirs) = &outcome {
        eprintln!("{}", other_version_notice(socket, theirs, version));
    }
    outcome
}
