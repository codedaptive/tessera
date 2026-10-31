//! `serve --mcp` as the proxy to the machine server.

use super::{install_ppid_watchdog, serve_direct, ServeEnv};
use crate::server::allowlist::ToolAllowlist;
use crate::server::anchor::resolve_repo_anchor;
use crate::server::daemon::{state_dir, ClientHello};
use crate::server::engine::Engine;
use crate::server::projects::{
    open_fake_project, project_idle_timeout, spawn_idle_closer, OpenProjects,
};
use crate::server::protocol::{Session, ToolRegistry};
use crate::server::proxy::{
    find_or_start_server, parse_host_ppid, run_proxy, spawn_detached_server, ProxyLink,
};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

/// Proxies the session on `input`/`output` to the machine server of this user's state dir (`ProxyLink`,
/// `run_proxy`), finding or starting it in the background. The client hello carries this process's pid, its
/// host's (`CODEGRAPH_HOST_PPID`, else its parent), `launch_dir`, `focus` and its raw `CODEGRAPH_MCP_TOOLS`;
/// the in-process fallback serves the same anchor, focus and allowlist from `registry`. The parent-pid
/// watchdog (`install_ppid_watchdog`) exits the process when its host is gone. A state dir that cannot be
/// named (a relative `CODEGRAPH_STATE_DIR`) is reported and the session served directly, as the fork does.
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
    let state = match state_dir(env.state_dir.as_deref(), env.home.as_deref()) {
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
    let engine = Arc::new(Engine::new(
        registry,
        OpenProjects::new(open_fake_project(), idle),
    ));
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
    let version = env!("CARGO_PKG_VERSION");
    let connect = move || find_or_start_server(&state, version, &hello, &spawn_detached_server);
    run_proxy(link, connect, input)
}
