use super::find_or_start_server;
use crate::daemon::ClientHello;
use crate::daemon::Daemon;
use crate::daemon::ServerPaths;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::sync::Mutex;

fn hello() -> ClientHello {
    ClientHello {
        codegraph_client: 1,
        pid: 1,
        host_pid: None,
        launch_dir: None,
        focus: vec![],
        tools: String::new(),
    }
}

fn engine() -> Engine {
    Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    )
}

fn never_start(_: &ServerPaths) -> std::io::Result<()> {
    panic!("started a second server")
}

#[test]
fn a_running_server_is_found_and_a_newer_one_is_never_replaced() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("find-running");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = Daemon::start(&paths, engine(), "7.0.0", None).unwrap();
    let no_replace = |_: bool| -> bool { panic!("asked to replace a server that is not older") };
    assert!(
        find_or_start_server(&tmp.path, "7.0.0", &hello(), &no_replace, &never_start).is_some()
    );
    assert!(
        find_or_start_server(&tmp.path, "6.0.0", &hello(), &no_replace, &never_start).is_none()
    );
    daemon.stop();
}

#[test]
fn an_older_server_is_offered_for_replacement_and_kept_when_it_stays() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("find-older");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = Daemon::start(&paths, engine(), "7.0.0", None).unwrap();
    let asked = Mutex::new(Vec::new());
    let keep = |answered: bool| -> bool {
        asked.lock().unwrap().push(answered);
        false
    };
    assert!(find_or_start_server(&tmp.path, "8.0.0", &hello(), &keep, &never_start).is_none());
    assert_eq!(*asked.lock().unwrap(), vec![true]);
    daemon.stop();
}

#[test]
fn with_no_server_it_asks_creates_the_state_dir_starts_one_and_connects() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("find-start");
    let state = tmp.join("state");
    let started: Mutex<Option<Daemon>> = Mutex::new(None);
    let start = |paths: &ServerPaths| -> std::io::Result<()> {
        *started.lock().unwrap() = Some(Daemon::start(paths, engine(), "7.0.0", None).unwrap());
        Ok(())
    };
    let asked = Mutex::new(Vec::new());
    let clear = |answered: bool| -> bool {
        asked.lock().unwrap().push(answered);
        true
    };
    assert!(find_or_start_server(&state, "7.0.0", &hello(), &clear, &start).is_some());
    assert_eq!(*asked.lock().unwrap(), vec![false]);
    started.lock().unwrap().take().unwrap().stop();
    let refuse = |_: &ServerPaths| Err(std::io::Error::other("no binary"));
    assert!(find_or_start_server(&state, "7.0.0", &hello(), &clear, &refuse).is_none());
}
