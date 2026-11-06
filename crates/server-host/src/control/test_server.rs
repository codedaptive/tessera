//! A machine server started in this test process, and lock records written by hand.

use crate::daemon::Daemon;
use crate::daemon::ServerLock;
use crate::daemon::ServerPaths;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;

/// A server of `version` for `paths`, in this process: it must never be signalled (that would be the test).
pub fn start(paths: &ServerPaths, version: &str) -> Daemon {
    let engine = Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    );
    Daemon::start(paths, engine, version, None).unwrap()
}

/// Writes a lock record for `paths` naming `pid` and `version`, started long ago, on a socket nothing serves.
pub fn write_lock(paths: &ServerPaths, pid: u32, version: &str) -> ServerLock {
    let lock = ServerLock {
        pid,
        version: version.into(),
        socket_path: paths.state_dir.join("nothing.sock").display().to_string(),
        started_at: 1,
        state_dir: paths.state_dir.display().to_string(),
        state_id: paths.state_id.clone(),
    };
    std::fs::write(&paths.pid_file, lock.encode()).unwrap();
    lock
}
