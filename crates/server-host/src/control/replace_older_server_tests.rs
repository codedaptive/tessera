use super::test_server::{start, write_lock};
use super::{replace_older_server, OlderServer};
use crate::server::daemon::ServerPaths;
use crate::shared::test_pids::dead_pid;
use crate::shared::test_repo::TempDir;

#[test]
fn no_server_dead_or_absent_clears_the_way() {
    let tmp = TempDir::new("replace-none");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    assert_eq!(
        replace_older_server(&paths, "2.0.0", false),
        OlderServer::NoServer
    );
    write_lock(&paths, dead_pid(), "1.0.0");
    assert_eq!(
        replace_older_server(&paths, "2.0.0", true),
        OlderServer::NoServer
    );
}

#[test]
fn a_server_not_older_or_not_proven_is_kept() {
    let _measurements = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("replace-kept");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = start(&paths, "2.0.0");
    assert_eq!(
        replace_older_server(&paths, "2.0.0", true),
        OlderServer::Kept
    );
    daemon.stop();
    write_lock(&paths, std::process::id(), "1.0.0");
    assert_eq!(
        replace_older_server(&paths, "2.0.0", false),
        OlderServer::Kept
    );
}
