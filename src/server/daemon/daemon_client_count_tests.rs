use super::daemon_start_tests::engine;
use super::{Daemon, ServerPaths};
use crate::server::test_repo::TempDir;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

fn wait_for(daemon: &Daemon, count: usize) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while daemon.client_count() != count && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(daemon.client_count(), count);
}

#[test]
fn counts_connections_while_they_are_served() {
    let tmp = TempDir::new("daemon-count");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = Daemon::start(&paths, engine(), "1", None).unwrap();
    assert_eq!(daemon.client_count(), 0);
    let a = UnixStream::connect(&daemon.socket_path).unwrap();
    let b = UnixStream::connect(&daemon.socket_path).unwrap();
    wait_for(&daemon, 2);
    drop(a);
    wait_for(&daemon, 1);
    drop(b);
    wait_for(&daemon, 0);
    daemon.stop();
}
