//! The launcher's answer to "may I start a server now?".

use super::{replace_older_server, OlderServer};
use crate::server::daemon::ServerPaths;
use std::path::Path;

/// Whether a launcher may start a server for the state dir `state` now: the `replace_older` step
/// `find_or_start_server` asks, with `answered` saying an older server answered the launcher's probe. A state
/// dir that cannot be described holds no server to replace (yes). Otherwise an older server is stopped first
/// (`replace_older_server`); one that stays (not older, not proven, or still shutting down) after it answered
/// this launcher means no, so the launcher never starts a second server beside one that answers.
pub fn may_start_server(state: &Path, version: &str, answered: bool) -> bool {
    ServerPaths::for_state_dir(state).is_none_or(|paths| {
        replace_older_server(&paths, version, answered) != OlderServer::Kept || !answered
    })
}
