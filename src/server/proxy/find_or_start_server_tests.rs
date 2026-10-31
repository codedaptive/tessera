use super::find_or_start_server;
use crate::server::daemon::{ClientHello, Daemon, ServerPaths};
use crate::server::engine::Engine;
use crate::server::projects::{open_fake_project, OpenProjects};
use crate::server::protocol::ToolRegistry;
use crate::server::test_repo::TempDir;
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

#[test]
fn a_running_server_is_found_without_starting_one() {
    let tmp = TempDir::new("find-running");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = Daemon::start(&paths, engine(), "7.0.0", None).unwrap();
    let start = |_: &ServerPaths| -> std::io::Result<()> { panic!("started a second server") };
    assert!(find_or_start_server(&tmp.path, "7.0.0", &hello(), &start).is_some());
    assert!(find_or_start_server(&tmp.path, "8.0.0", &hello(), &start).is_none());
    daemon.stop();
}

#[test]
fn with_no_server_it_creates_the_state_dir_starts_one_and_connects() {
    let tmp = TempDir::new("find-start");
    let state = tmp.join("state");
    let started: Mutex<Option<Daemon>> = Mutex::new(None);
    let start = |paths: &ServerPaths| -> std::io::Result<()> {
        *started.lock().unwrap() = Some(Daemon::start(paths, engine(), "7.0.0", None).unwrap());
        Ok(())
    };
    assert!(find_or_start_server(&state, "7.0.0", &hello(), &start).is_some());
    started.lock().unwrap().take().unwrap().stop();
    let refuse = |_: &ServerPaths| Err(std::io::Error::other("no binary"));
    assert!(find_or_start_server(&state, "7.0.0", &hello(), &refuse).is_none());
}
