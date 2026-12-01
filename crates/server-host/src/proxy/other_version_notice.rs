//! The stderr line of a relay that found a server of another version.

use std::path::Path;

/// The line `connect_with_hello` and `find_or_start_server` print when a server of version `theirs`, not
/// older than `ours`, answers on `socket`: the session is served in-process, never piped through it.
pub(super) fn other_version_notice(socket: &Path, theirs: &str, ours: &str) -> String {
    format!(
        "[CodeGraph MCP] Found a server on {} but version ({theirs}) differs from ours ({ours}); serving this \
         session in-process.",
        socket.display()
    )
}
