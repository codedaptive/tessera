use super::daemon_start_tests::engine;
use super::{Daemon, ServerPaths};
use crate::shared::test_repo::TempDir;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::net::UnixStream;

#[test]
fn stop_abandons_blocked_maintenance_without_recording_after_release() {
    let _measurement = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("daemon-maintenance-blocked");
    super::daemon_start_tests::seed_overdue(&tmp.path);
    let path = tmp.join(crate::server::maintenance::MAINTENANCE_RECORD_FILE);
    let prior = std::fs::read(&path).unwrap();
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let (entered, received) = std::sync::mpsc::channel();
    let (release, released) = std::sync::mpsc::channel();
    let (dropped, drop_received) = std::sync::mpsc::channel();
    let fake = std::sync::Arc::new(super::daemon_start_tests::MaintenanceBuilder {
        calls: std::sync::atomic::AtomicUsize::new(0),
        entered, release: Some(std::sync::Mutex::new(released)), dropped: Some(dropped),
    });
    let daemon = Daemon::start(&paths, engine().with_builder(fake), "1", None).unwrap();
    received.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
    let (stopped, stop_received) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        daemon.stop();
        drop(daemon);
        stopped.send(()).unwrap();
    });
    stop_received.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
    release.send(()).unwrap();
    drop_received.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
    assert_eq!(std::fs::read(path).unwrap(), prior);
}

#[test]
fn closes_its_clients_and_removes_its_lock_and_socket() {
    let _measurements = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("daemon-stop");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = Daemon::start(&paths, engine(), "1", None).unwrap();
    let mut client = BufReader::new(UnixStream::connect(&daemon.socket_path).unwrap());
    let mut hello = String::new();
    client.read_line(&mut hello).unwrap();
    daemon.stop();
    let mut rest = String::new();
    // End of stream: the server closed the connection it was serving.
    client.read_to_string(&mut rest).unwrap();
    assert_eq!(rest, "");
    assert!(!paths.pid_file.exists());
    assert!(!daemon.socket_path.exists());
    assert!(daemon.engine.projects.open(&tmp.path).is_err());
    daemon.stop();
}

#[test]
fn daemon_stop_settles_live_measurement() {
    let _measurements = crate::sync::measurement_test_lock();
    let tmp = TempDir::new("daemon-stop-measurement");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = Daemon::start(&paths, engine(), "1", None).unwrap();
    crate::server::engine::shutdown_settles_measurement::shutdown_settles_measurement(move || daemon.stop());
}
