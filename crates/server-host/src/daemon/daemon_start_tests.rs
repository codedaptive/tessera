use super::{Daemon, DaemonStartError, ServerHello, ServerLock, ServerPaths};
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;

pub fn engine() -> Engine {
    Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    )
}

#[test]
fn takes_the_lock_listens_and_greets_every_connection_with_its_hello() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-start");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = Daemon::start(&paths, engine(), "9.9.9", None).unwrap();
    assert_eq!(daemon.socket_path, paths.sockets[0]);
    let lock = ServerLock::decode(&std::fs::read_to_string(&paths.pid_file).unwrap()).unwrap();
    assert_eq!(lock, daemon.lock);
    assert_eq!(
        (lock.pid, lock.version.as_str()),
        (std::process::id(), "9.9.9")
    );
    assert_eq!(lock.socket_path, daemon.socket_path.to_str().unwrap());
    assert_eq!(lock.state_id, paths.state_id);
    let mut line = String::new();
    BufReader::new(UnixStream::connect(&daemon.socket_path).unwrap())
        .read_line(&mut line)
        .unwrap();
    let hello: ServerHello = serde_json::from_str(&line).unwrap();
    assert_eq!(
        hello,
        ServerHello {
            codegraph: "9.9.9".into(),
            pid: lock.pid,
            socket_path: lock.socket_path,
            protocol: 1
        }
    );
    daemon.stop();
}

#[test]
fn a_second_server_for_the_state_dir_is_refused_naming_the_holder() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-taken");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let first = Daemon::start(&paths, engine(), "1", None).unwrap();
    let refused = Daemon::start(&paths, engine(), "1", None).err().unwrap();
    let DaemonStartError::LockHeld {
        existing: Some(holder),
        contents: Some(text),
    } = refused
    else {
        panic!("{refused:?}");
    };
    assert_eq!(holder, first.lock);
    assert_eq!(text, first.lock.encode());
    first.stop();
}

#[test]
fn a_failed_bind_leaves_no_lock_behind() {
    let tmp = TempDir::new("daemon-nobind");
    let mut paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    paths.sockets = vec![tmp.join("missing/dir/server.sock")];
    let err = Daemon::start(&paths, engine(), "1", None).err().unwrap();
    assert!(
        err.to_string()
            .starts_with("Cannot listen on the server socket"),
        "{err}"
    );
    assert!(!paths.pid_file.exists());
}
