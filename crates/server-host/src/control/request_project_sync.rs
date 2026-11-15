//! Asking the running server's builder to sync one project.

use super::sync_exchange::sync_exchange;
use super::SyncRouteOutcome;
use crate::daemon::ServerPaths;
use crate::proxy::read_server_hello;
use crate::proxy::server_candidates;
use std::io::BufReader;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// Asks the server of `paths`' state dir to sync `root` through its builder, as the fork's routed sync: on
/// each candidate socket in turn, connect and read the server's hello (protocol 1) within `hello_timeout`; a
/// socket that refuses, or sends no such hello in time, is passed over. The first that does carries the
/// exchange (`sync_exchange`), whose answer this returns; the sync itself has no timeout. `NoServer` when no
/// candidate answered.
pub fn request_project_sync(paths: &ServerPaths, root: &Path, hello_timeout: Duration) -> SyncRouteOutcome {
    for socket in server_candidates(paths) {
        let Ok(mut stream) = UnixStream::connect(&socket) else {
            continue;
        };
        match read_server_hello(&mut stream, hello_timeout) {
            Some(hello) if hello.protocol == 1 => {
                return sync_exchange(BufReader::new(&stream), &stream, root);
            }
            _ => continue,
        }
    }
    SyncRouteOutcome::NoServer
}
