//! Starting the machine server's HTTP listener.

use super::{accept_http_connections, record_http_port, HttpListener, HttpSessions, HttpShared};
use crate::engine::Engine;
use std::collections::HashMap;
use std::io::Write;
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

/// Listens for MCP over HTTP on 127.0.0.1 at the port recorded in `port_file` (recording one first when there
/// is none, `record_http_port`), never on another port, since every client's URL names the recorded one, and
/// never on all interfaces (spec item 20). Its accept loop (`accept_http_connections`) serves `engine`
/// with `process_tools` as the allowlist of a session whose `initialize` names none, and ends when `stopping`
/// is set. When the port cannot be recorded or bound (another program holds it), writes one line to `log`
/// saying so and that the socket keeps serving, and returns None: HTTP is never a reason for the server not
/// to start.
pub fn start_http_listener(
    port_file: &Path,
    engine: Arc<Engine>,
    process_tools: Option<String>,
    stopping: Arc<AtomicBool>,
    log: &mut dyn Write,
) -> Option<HttpListener> {
    let port = match record_http_port(port_file) {
        Ok(port) => port,
        Err(e) => {
            let _ = writeln!(
                log,
                "MCP over HTTP is off: no port from {} ({e}); sessions use the socket.",
                port_file.display()
            );
            return None;
        }
    };
    let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, port)) {
        Ok(listener) => listener,
        Err(e) => {
            let _ = writeln!(
                log,
                "MCP over HTTP is off: cannot listen on 127.0.0.1:{port} ({e}); sessions use the socket."
            );
            return None;
        }
    };
    let shared = Arc::new(HttpShared {
        engine,
        process_tools,
        sessions: HttpSessions::default(),
        server_pid: std::process::id(),
    });
    let connections = Arc::new(Mutex::new(HashMap::new()));
    let (accepted, loop_stopping) = (connections.clone(), stopping.clone());
    Some(HttpListener {
        port,
        connections,
        thread: Some(std::thread::spawn(move || {
            accept_http_connections(listener, shared, accepted, loop_stopping)
        })),
        stopping,
    })
}
