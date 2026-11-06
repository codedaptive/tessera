//! `serve --mcp` as the detached machine server.

use super::install_liveness_watchdog;
use super::serve_builder;
use super::serve_engine;
use ::cli_support::ServeEnv;
use ::server_host::control::judge_lock_holder;
use ::server_host::control::probe_server_identity;
use ::server_host::control::LockHolder;
use ::server_host::daemon::clear_stale_server_lock;
use ::server_host::daemon::client_sweep_interval;
use ::server_host::daemon::ensure_state_dir;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::wait_for_stop_signal;
use ::server_host::daemon::Daemon;
use ::server_host::daemon::DaemonStartError;
use ::server_host::daemon::ServerPaths;
use ::host_lock::lockfile::is_process_alive;
use ::server_core::projects::project_idle_timeout;
use ::server_core::protocol::ToolRegistry;
use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Rounds of take-the-lock, as the fork's: the lock resolves on the first in practice, and the rest only
/// cover clearing a stale lock (a dead holder, one that did not answer as the server, a copied record).
const TAKEOVER_ATTEMPTS: usize = 5;
const TAKEOVER_RETRY: Duration = Duration::from_millis(100);
/// How long a probe of the lock's holder waits for its hello.
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);

/// Runs this process as the machine server of the user's state dir until SIGTERM or SIGINT, and returns the
/// exit code; `errors` is its log (`<state>/server.log`). As the fork's `startDaemonProcess`: a lock held by a
/// live server (`judge_lock_holder`) means this one is redundant, so it says so and exits 0 (its launcher
/// connects to the holder); a stale lock is cleared (`clear_stale_server_lock`, only while it still holds the
/// text judged) and taken on the next round; a state dir it cannot name, create or bind in exits 1, and the
/// launcher serves its session in-process. Once serving, it sweeps for dead clients and runs the liveness
/// watchdog (its heartbeat goes through the shared open-project table). Its engine opens projects from their
/// indexes and runs the index builder of the state dir (`serve_builder`: started by the first tool call,
/// stopped once the server has stopped). The server never exits for being idle.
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
    let registry = std::sync::Arc::new(registry);
    // One builder for every attempt: only the attempt that becomes the server answers calls, and only a call
    // starts it.
    let builder = serve_builder(env);
    let version = env!("CARGO_PKG_VERSION");
    let mut attempts = 0;
    let daemon = loop {
        if attempts == TAKEOVER_ATTEMPTS {
            let _ = writeln!(
                errors,
                "[CodeGraph daemon] Could not acquire the server lock; exiting."
            );
            return 0;
        }
        attempts += 1;
        let engine = serve_engine(registry.clone(), idle, builder.clone());
        let (existing, contents) = match Daemon::start(&paths, engine, version, env.tools.clone()) {
            Ok(daemon) => break daemon,
            Err(DaemonStartError::LockHeld { existing, contents }) => (existing, contents),
            Err(why) => {
                let _ = writeln!(errors, "[CodeGraph daemon] {why}");
                return 1;
            }
        };
        let probe = |lock: &_| probe_server_identity(lock, PROBE_TIMEOUT);
        let holder = judge_lock_holder(
            existing.as_ref(),
            &paths.state_id,
            now_ms(),
            &is_process_alive,
            &probe,
        );
        let LockHolder::Stale { disproved_live } = holder else {
            let pid = existing.map_or("unknown".to_string(), |l| l.pid.to_string());
            let _ = writeln!(
                errors,
                "[CodeGraph daemon] Another server (pid {pid}) already holds the lock; exiting."
            );
            return 0;
        };
        if let Some(contents) = contents {
            clear_stale_server_lock(&paths.pid_file, &contents, disproved_live);
        }
        std::thread::sleep(TAKEOVER_RETRY);
    };
    let projects = daemon.engine.projects.clone();
    install_liveness_watchdog(env, move || drop(projects.roots()));
    if let Some(every) = client_sweep_interval(env.client_sweep.as_deref()) {
        daemon.sweep_dead_clients_every(every);
    }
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
    if let Some(builder) = &builder {
        builder.stop();
    }
    0
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
