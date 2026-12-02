use super::other_version_notice::other_version_notice;
use std::path::Path;

#[test]
fn the_notice_names_the_socket_both_versions_and_that_the_session_does_not_use_it() {
    assert_eq!(
        other_version_notice(Path::new("/s/server.sock"), "9.0.0", "1.0.0"),
        "[CodeGraph MCP] Found a server on /s/server.sock but version (9.0.0) differs from ours (1.0.0); this \
         session does not use it."
    );
}
