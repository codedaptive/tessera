use super::may_start_server;
use super::test_server::start;
use crate::server::daemon::ServerPaths;
use crate::shared::test_repo::TempDir;

#[test]
fn an_empty_state_dir_may_start_a_server() {
    let tmp = TempDir::new("may-start-empty");
    assert!(may_start_server(&tmp.path, "2.0.0", false));
    assert!(may_start_server(&tmp.path, "2.0.0", true));
}

#[test]
fn a_kept_server_that_answered_forbids_a_start_and_one_that_did_not_allows_it() {
    let _measurements = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("may-start-kept");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = start(&paths, "2.0.0");
    assert!(!may_start_server(&tmp.path, "2.0.0", true));
    assert!(may_start_server(&tmp.path, "2.0.0", false));
    daemon.stop();
}
