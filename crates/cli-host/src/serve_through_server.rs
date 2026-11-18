//! `serve --mcp` as the proxy to the machine server.

use super::install_liveness_watchdog;
use super::install_ppid_watchdog;
use super::serve_direct;
use super::serve_engine;
use ::cli_support::ServeEnv;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_host::control::may_start_server;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::ClientHello;
use ::server_core::projects::project_idle_timeout;
use ::server_core::projects::spawn_idle_closer;
use ::server_host::protocol::Session;
use ::server_core::protocol::ToolRegistry;
use ::server_host::proxy::find_or_start_server;
use ::server_host::proxy::parse_daemon_retry;
use ::server_host::proxy::parse_host_ppid;
use ::server_host::proxy::run_proxy;
use ::server_host::proxy::spawn_detached_server;
use ::server_host::proxy::ProxyLink;
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

/// Proxies the session on `input`/`output` to the machine server of this user's state dir (`ProxyLink`,
/// `run_proxy`), finding or starting it in the background. The client hello carries this process's pid, its
/// host's (`CODEGRAPH_HOST_PPID`, else its parent), `launch_dir`, `focus` and its raw `CODEGRAPH_MCP_TOOLS`;
/// the in-process fallback serves the same anchor, focus and allowlist from `registry`. The parent-pid
/// watchdog (`install_ppid_watchdog`) exits the process when its host is gone, and the liveness watchdog
/// beats through the link. Before starting a server it stops one of an older release
/// (`may_start_server`); while no server serves the session it tries again with the
/// `CODEGRAPH_DAEMON_RETRY_MS` backoff. A state dir that cannot be named (a relative `CODEGRAPH_STATE_DIR`) is
/// reported and the session served directly, as the fork does.
pub fn serve_through_server(
    launch_dir: &Path,
    focus: &[String],
    registry: ToolRegistry,
    env: &ServeEnv,
    input: impl BufRead,
    output: impl Write + Send + 'static,
    errors: &mut dyn Write,
) -> std::io::Result<()> {
    install_ppid_watchdog(env);
    let state = match state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()) {
        Ok(state) => state,
        Err(why) => {
            let _ = writeln!(
                errors,
                "[CodeGraph MCP] {why} Serving this session in-process."
            );
            return serve_direct(launch_dir, focus, registry, env, input, output);
        }
    };
    let tools = env.tools.clone().unwrap_or_default();
    let idle = project_idle_timeout(env.project_idle.as_deref());
    // The fallback opens projects from their indexes but runs no builder: the machine server's builder is
    // the one builder of this state dir, so a session served here answers from the indexes that exist. Its idle
    // close keeps the roots pinned in this state dir's registry, as every engine's does.
    let engine = Arc::new(serve_engine(registry, idle, None, Some(&state)));
    spawn_idle_closer(engine.projects.clone());
    let fallback = Session::shared(Some(resolve_repo_anchor(launch_dir)), focus, engine)
        .with_allowlist(ToolAllowlist::told(&tools));
    let host = parse_host_ppid(env.host_ppid.as_deref());
    let hello = ClientHello {
        codegraph_client: 1,
        pid: std::process::id(),
        host_pid: host.or(Some(env.parent_pid)),
        launch_dir: Some(launch_dir.to_string_lossy().into_owned()),
        focus: focus.to_vec(),
        tools,
    };
    let link = ProxyLink::new(fallback, Box::new(output));
    let beat = link.clone();
    install_liveness_watchdog(env, move || beat.heartbeat());
    let version = env!("CARGO_PKG_VERSION");
    let connect = move || {
        // An older server is stopped first; one that stays (not proven, or still shutting down) after it
        // answered this launcher leaves the session in-process.
        let replace = |answered: bool| may_start_server(&state, version, answered);
        find_or_start_server(&state, version, &hello, &replace, &spawn_detached_server)
    };
    let retry = parse_daemon_retry(env.daemon_retry.as_deref(), env.daemon_retry_max.as_deref());
    run_proxy(link, connect, retry, input)
}
