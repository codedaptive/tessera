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

/// What one round over the candidate sockets found.
enum Found {
    Server(UnixStream),
    Older,
    Other,
    Nothing,
}

/// A connection to the server of `state_dir`, of exactly `version`, with `hello` sent, or None when the
/// session must be served in-process. As the fork's launcher: try every candidate socket. A server of another
/// version that is not older ends the search at once (None): the session is never piped through it. When an
/// older one answers, or none does, `replace_older` is asked first (with whether an older one answered; it
/// stops one of an older release and returns whether a server may be started now); then the state dir is
/// created, `start` called (it spawns the detached server) and the sockets tried for up to 6 seconds.
pub fn find_or_start_server(
    state_dir: &Path,
    version: &str,
    hello: &ClientHello,
    replace_older: &dyn Fn(bool) -> bool,
    start: &dyn Fn(&ServerPaths) -> std::io::Result<()>,
) -> Option<UnixStream> {
    let try_all = || -> Found {
        let Some(paths) = ServerPaths::for_state_dir(state_dir) else {
            return Found::Nothing;
        };
        for socket in server_candidates(&paths) {
            match connect_with_hello(&socket, version, HELLO_TIMEOUT, hello) {
                ServerConnect::Connected(stream) => return Found::Server(stream),
                ServerConnect::OlderVersion(_) => return Found::Older,
                ServerConnect::OtherVersion(_) => return Found::Other,
                ServerConnect::Unreachable => {}
            }
        }
        Found::Nothing
    };
    let answered = match try_all() {
        Found::Server(stream) => return Some(stream),
        Found::Other => return None,
        Found::Older => true,
        Found::Nothing => false,
    };
    if !replace_older(answered) {
        return None;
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
        match try_all() {
            Found::Server(stream) => return Some(stream),
            Found::Older | Found::Other => return None,
            Found::Nothing => {}
        }
    }
    None
}
