//! `serve --mcp` as the detached machine server.

use super::ServeEnv;
use crate::server::daemon::{
    ensure_state_dir, state_dir, wait_for_stop_signal, Daemon, DaemonStartError, ServerPaths,
};
use crate::server::engine::Engine;
use crate::server::projects::{open_fake_project, project_idle_timeout, OpenProjects};
use crate::server::protocol::ToolRegistry;
use std::io::Write;

/// Runs this process as the machine server of the user's state dir until SIGTERM or SIGINT, and returns the
/// exit code; `errors` is its log (`<state>/server.log`). As the fork's `startDaemonProcess`: a lock another
/// server holds means this one is redundant, so it says so and exits 0 (its launcher connects to the holder);
/// a state dir it cannot name, create or bind in exits 1, and the launcher serves its session in-process.
/// The server never exits for being idle.
pub fn run_server_process(registry: ToolRegistry, env: &ServeEnv, errors: &mut dyn Write) -> i32 {
    let paths = state_dir(env.state_dir.as_deref(), env.home.as_deref()).and_then(|dir| {
        ensure_state_dir(&dir)
            .map_err(|e| format!("Cannot create the state dir {}: {e}", dir.display()))?;
        ServerPaths::for_state_dir(&dir).ok_or(format!("The state dir {} is gone.", dir.display()))
    });
    let paths = match paths {
        Ok(paths) => paths,
        Err(why) => {
            let _ = writeln!(errors, "[CodeGraph daemon] {why}");
            return 1;
        }
    };
    let idle = project_idle_timeout(env.project_idle.as_deref());
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), idle));
    let version = env!("CARGO_PKG_VERSION");
    let daemon = match Daemon::start(&paths, engine, version, env.tools.clone()) {
        Ok(daemon) => daemon,
        Err(why @ DaemonStartError::LockHeld { .. }) => {
            let _ = writeln!(errors, "[CodeGraph daemon] {why} Exiting.");
            return 0;
        }
        Err(why) => {
            let _ = writeln!(errors, "[CodeGraph daemon] {why}");
            return 1;
        }
    };
    let pid = daemon.lock.pid;
    let socket = daemon.socket_path.display();
    let _ = writeln!(
        errors,
        "[CodeGraph daemon] Listening on {socket} (pid {pid}, v{version})."
    );
    let signal = wait_for_stop_signal();
    let clients = daemon.client_count();
    let _ = writeln!(
        errors,
        "[CodeGraph daemon] Shutting down ({signal}; clients={clients})."
    );
    daemon.stop();
    0
}
