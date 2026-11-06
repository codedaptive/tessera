//! `serve --mcp` as one stdio session served by this process alone.

use super::{install_liveness_watchdog, serve_builder, serve_engine, ServeEnv};
use crate::server::allowlist::ToolAllowlist;
use crate::server::anchor::resolve_repo_anchor;
use crate::server::projects::{project_idle_timeout, spawn_idle_closer};
use crate::server::protocol::{serve_lines, Session, ToolRegistry};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

/// Serves one session on `input`/`output` from an engine of this process (the fork's direct mode): anchored
/// at `launch_dir`, with `focus` and this process's `CODEGRAPH_MCP_TOOLS`, its projects opened from their
/// indexes and closed after the idle timeout like the server's, with the liveness watchdog beating through its
/// open-project table. The process is a server of its own, so it runs the index builder too (`serve_builder`:
/// started by the first tool call). Returns once `input` closes, after letting go of every project and
/// ending every status measurement, then stopping the builder, with the first read or write error otherwise.
pub fn serve_direct(
    launch_dir: &Path,
    focus: &[String],
    registry: ToolRegistry,
    env: &ServeEnv,
    input: impl BufRead,
    output: impl Write,
) -> std::io::Result<()> {
    let idle = project_idle_timeout(env.project_idle.as_deref());
    let engine = Arc::new(serve_engine(registry, idle, serve_builder(env)));
    let closer = spawn_idle_closer(engine.projects.clone());
    let beat = engine.projects.clone();
    install_liveness_watchdog(env, move || drop(beat.roots()));
    let session = Session::shared(Some(resolve_repo_anchor(launch_dir)), focus, engine.clone())
        .with_allowlist(ToolAllowlist::untold(env.tools.as_deref()));
    let served = serve_lines(&session, input, output);
    engine.stop();
    let _ = closer.join();
    if let Some(builder) = &engine.builder {
        builder.stop();
    }
    served
}
