//! Finding the machine server, or starting it.

use super::{connect_with_hello, server_candidates, ServerConnect};
use crate::server::daemon::{ensure_state_dir, ClientHello, ServerPaths};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

/// How long a launcher waits for a server it started to answer, and how often it tries meanwhile (the
/// fork's `DAEMON_CONNECT_BUDGET_MS` and retry delay).
const START_BUDGET: Duration = Duration::from_secs(6);
const RETRY: Duration = Duration::from_millis(25);
/// How long one try waits for a server's hello once connected (the fork's `DAEMON_HELLO_TIMEOUT_MS`).
const HELLO_TIMEOUT: Duration = Duration::from_secs(3);

/// A connection to the server of `state_dir`, of exactly `version`, with `hello` sent, or None when the
/// session must be served in-process. As the fork's launcher: try every candidate socket; when none answers,
/// create the state dir, call `start` (it spawns the detached server) and keep trying for up to 6 seconds.
/// A server of another version ends the search at once (None): the session is never piped through it, and
/// starting another would only lose the lock to it.
pub fn find_or_start_server(
    state_dir: &Path,
    version: &str,
    hello: &ClientHello,
    start: &dyn Fn(&ServerPaths) -> std::io::Result<()>,
) -> Option<UnixStream> {
    let try_all = || -> Option<Option<UnixStream>> {
        let paths = ServerPaths::for_state_dir(state_dir)?;
        for socket in server_candidates(&paths) {
            match connect_with_hello(&socket, version, HELLO_TIMEOUT, hello) {
                ServerConnect::Connected(stream) => return Some(Some(stream)),
                ServerConnect::OtherVersion(_) => return Some(None),
                ServerConnect::Unreachable => {}
            }
        }
        None
    };
    if let Some(found) = try_all() {
        return found;
    }
    ensure_state_dir(state_dir).ok()?;
    let paths = ServerPaths::for_state_dir(state_dir)?;
    if let Err(e) = start(&paths) {
        eprintln!("[CodeGraph MCP] Could not start the CodeGraph server ({e}).");
        return None;
    }
    let deadline = Instant::now() + START_BUDGET;
    while Instant::now() < deadline {
        std::thread::sleep(RETRY);
        if let Some(found) = try_all() {
            return found;
        }
    }
    None
}
