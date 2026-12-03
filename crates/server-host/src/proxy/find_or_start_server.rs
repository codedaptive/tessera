//! Finding the machine server, or starting it, for a relay.

use super::other_version_notice::other_version_notice;
use super::{reach_server, ReachFailure};
use crate::daemon::ClientHello;
use crate::daemon::ServerPaths;
use crate::local_ipc::LocalStream;
use std::path::Path;

/// A connection to the server of `state_dir`, of exactly `version`, with `hello` sent, or None when no such
/// server could be reached or started: `reach_server`'s search with `hello` serialized. Of its failures, a
/// server of another version that is not older and a start that failed are reported on stderr; the others
/// pass silently, and the relay tries again later.
pub fn find_or_start_server(
    state_dir: &Path,
    version: &str,
    hello: &ClientHello,
    replace_older: &dyn Fn(bool) -> bool,
    start: &dyn Fn(&ServerPaths) -> std::io::Result<()>,
) -> Option<LocalStream> {
    let line = serde_json::to_string(hello).unwrap_or_default();
    let reached = reach_server(state_dir, version, &line, replace_older, start);
    match &reached {
        Err(ReachFailure::OtherVersion { socket, theirs, .. }) => {
            eprintln!("{}", other_version_notice(socket, theirs, version));
        }
        Err(ReachFailure::StartFailed { error }) => {
            eprintln!("[CodeGraph MCP] Could not start the CodeGraph server ({error}).");
        }
        _ => {}
    }
    reached.ok()
}
