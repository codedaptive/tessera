use super::probe_server_identity;
use crate::server::daemon::{Daemon, ServerPaths};
use crate::server::engine::Engine;
use crate::server::projects::{open_fake_project, OpenProjects};
use crate::server::protocol::ToolRegistry;
use crate::shared::test_repo::TempDir;
use std::time::Duration;

#[test]
fn only_a_server_whose_hello_names_the_locks_pid_and_version_is_proven() {
    let _measurements = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("probe-identity");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let engine = Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    );
    let daemon = Daemon::start(&paths, engine, "1.2.3", None).unwrap();
    let proven = daemon.lock.clone();
    let wait = Duration::from_secs(1);
    assert!(probe_server_identity(&proven, wait));
    let mut other_pid = proven.clone();
    other_pid.pid += 1;
    assert!(!probe_server_identity(&other_pid, wait));
    let mut other_version = proven.clone();
    other_version.version = "9.9.9".into();
    assert!(!probe_server_identity(&other_version, wait));
    daemon.stop();
    assert!(!probe_server_identity(&proven, wait));
}
