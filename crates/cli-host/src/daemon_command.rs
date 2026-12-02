//! `<program> daemon [--stop]`.

use ::cli_support::format_duration;
use ::cli_support::Glyphs;
use ::cli_support::ServeEnv;
use ::server_host::control::probe_server;
use ::server_host::control::stop_server;
use ::server_host::control::StopOutcome;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::ServerPaths;
use ::server_host::http::{probe_http_server, read_http_port, HttpProbe};
use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long `--stop` waits for the signalled server to exit. The fork waits 20 s, most of it for query workers
/// still starting up; this server has none, and its shutdown (close every connection and project) takes well
/// under 10 s.
const SERVER_STOP_WAIT: Duration = Duration::from_secs(10);

/// The fork's `codegraph daemon [--stop]` (alias `daemons`) for the one server of the state dir in `env`
/// (`CODEGRAPH_STATE_DIR`, else `$XDG_STATE_HOME/tessera` when it is absolute, else `~/.local/state/tessera`):
/// without arguments, prints its pid, version, uptime, socket, MCP over HTTP (`http_status`) and state dir to
/// `out`, or that none runs; with `--stop`, stops it (`stop_server`: proven by its hello, SIGTERM (a kill off unix), a wait)
/// and says how that went. Returns the exit code: 1 when the server could not be stopped or
/// reached, or for an unknown argument (on `err`). Status lines colour their glyph as the fork's
/// `success`/`info`/`error` helpers do (codegraph.ts:352-374): green, blue, red.
pub fn daemon_command(
    args: &[String],
    env: &ServeEnv,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let c = &glyphs.colors;
    let mut stop = false;
    for arg in args {
        if arg == "--stop" {
            stop = true;
        } else if arg.starts_with('-') {
            let _ = writeln!(err, "error: unknown option '{arg}'");
            return 1;
        } else {
            let _ = writeln!(
                err,
                "error: too many arguments for 'daemon'. Expected 0 arguments but got 1."
            );
            return 1;
        }
    }
    let dir = match state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()) {
        Ok(dir) => dir,
        Err(why) => {
            let _ = writeln!(
                err,
                "{} Failed to reach the CodeGraph server: {why}",
                c.paint(c.red, glyphs.err)
            );
            return 1;
        }
    };
    let none = |out: &mut dyn Write| {
        let _ = writeln!(out, "{} No CodeGraph server running.", c.paint(c.blue, glyphs.info));
        0
    };
    // A state dir that does not exist has no server.
    let Some(paths) = ServerPaths::for_state_dir(&dir) else {
        return none(out);
    };
    if !stop {
        let Some(server) = probe_server(&paths) else {
            return none(out);
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let up = format_duration(now.saturating_sub(server.started_at));
        let _ = writeln!(out, "pid {}  v{}  up {up}", server.pid, server.version);
        let _ = writeln!(out, "socket: {}", server.socket_path);
        let _ = writeln!(out, "http: {}", http_status(&paths, server.pid));
        let _ = writeln!(out, "state dir: {}", server.state_dir);
        return 0;
    }
    let report = stop_server(&paths, None, SERVER_STOP_WAIT);
    let pid = report.pid.unwrap_or(0);
    match report.outcome {
        StopOutcome::Stopped => {
            let version = report.version.unwrap_or_default();
            let _ = writeln!(
                out,
                "{} Stopped the CodeGraph server (pid {pid}, v{version}).",
                c.paint(c.green, glyphs.ok)
            );
            0
        }
        StopOutcome::NotRunning => none(out),
        StopOutcome::StillRunning => {
            let _ = writeln!(
                err,
                "{} The CodeGraph server (pid {pid}) did not exit when asked to stop. Stop it with `kill -9 {pid}`.",
                c.paint(c.red, glyphs.err)
            );
            1
        }
        // `Kept` comes only from an only-if-older stop, which this command never asks for.
        StopOutcome::Unverified | StopOutcome::Kept => {
            let _ = writeln!(
                err,
                "{} Process {pid} holds the server lock but did not answer as the CodeGraph server, so it was left \
                 running. If it is not a CodeGraph server, delete the stale server.pid in the state dir.",
                c.paint(c.red, glyphs.err)
            );
            1
        }
    }
}

/// What serves MCP over HTTP for the server with `pid`: its URL when the recorded port answers with that pid;
/// otherwise why sessions use the socket: no port recorded or readable, nothing listening on it, or
/// another program holding it (something accepts a connection there but does not answer with this server's
/// `Codegraph-Server-Pid`).
fn http_status(paths: &ServerPaths, pid: u32) -> String {
    let port = match read_http_port(&paths.http_port_file) {
        Ok(Some(port)) => port,
        Ok(None) => return "no port recorded".to_string(),
        Err(e) => return format!("cannot read the port record: {e}"),
    };
    match probe_http_server(port) {
        HttpProbe::Serves { pid: answered } if answered == pid => format!("http://127.0.0.1:{port}/mcp"),
        HttpProbe::Serves { .. } | HttpProbe::Other => {
            format!("port {port} is held by another program; sessions use the socket")
        }
        HttpProbe::Nothing => format!("not listening on port {port}"),
    }
}
