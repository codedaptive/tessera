//! Asking the running server's builder to sync one project.

use super::first_server_connection::first_server_connection;
use super::sync_exchange::sync_exchange;
use super::SyncRouteOutcome;
use crate::daemon::ServerPaths;
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;

/// Asks the server of `paths`' state dir to sync `root` through its builder, as the fork's routed sync: the first
/// candidate socket whose protocol-1 hello comes within `hello_timeout` (`first_server_connection`) carries the
/// exchange (`sync_exchange`), whose answer this returns; the sync itself has no timeout. `NoServer` when no
/// candidate answered.
pub fn request_project_sync(paths: &ServerPaths, root: &Path, hello_timeout: Duration) -> SyncRouteOutcome {
    match first_server_connection(paths, hello_timeout) {
        Some(stream) => sync_exchange(BufReader::new(&stream), &stream, root),
        None => SyncRouteOutcome::NoServer,
    }
}
