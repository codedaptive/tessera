//! `tessera serve --mcp` as hosts run it: real processes over a real socket. Each test has its own state dir
//! (`CODEGRAPH_STATE_DIR`), so the machine's own server is never touched. The binary serves no tools yet (the
//! tools lane's registry plugs in later), so a tool call proves the routing by its "Unknown tool" answer.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// One `serve --mcp` process: its stdin, and its stdout lines as they arrive.
struct Launcher {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
}

impl Launcher {
    fn start(state: &Path, cwd: &Path, extra: &[(&str, &str)]) -> Launcher {
        let mut child = Command::new(env!("CARGO_BIN_EXE_tessera"))
            .args(["serve", "--mcp"])
            .current_dir(cwd)
            .env("CODEGRAPH_STATE_DIR", state)
            .env_remove("CODEGRAPH_NO_DAEMON")
            .env_remove("CODEGRAPH_MCP_TOOLS")
            .envs(extra.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn tessera");
        let stdout = child.stdout.take().unwrap();
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = tx.send(line);
            }
        });
        let stdin = child.stdin.take();
        Launcher {
            child,
            stdin,
            lines,
        }
    }

    fn request(&mut self, id: u64, method: &str, params: Value) -> Value {
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.stdin.as_mut().unwrap(), "{line}").unwrap();
        let reply = self
            .lines
            .recv_timeout(Duration::from_secs(10))
            .expect("a reply");
        let reply: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(reply["id"], json!(id), "{reply}");
        reply
    }

    /// Closes stdin, as a host that exits does, and returns the exit code.
    fn finish(mut self) -> i32 {
        drop(self.stdin.take());
        self.child.wait().unwrap().code().unwrap_or(-1)
    }
}

/// A temp dir with a one-commit repository at `repo/` and a state dir path; stops the server it finds in the
/// state dir when dropped, so a failing test leaves no process behind.
struct Fixture {
    r: super::Repo,
}

impl Fixture {
    fn new(tag: &str) -> Fixture {
        Fixture {
            r: super::Repo::new(&format!("proc-{tag}")),
        }
    }
    fn repo(&self) -> PathBuf {
        self.r.repo()
    }
    fn state(&self) -> PathBuf {
        self.r.dir.join("state")
    }
    fn server_lock(&self) -> Option<Value> {
        let raw = std::fs::read_to_string(self.state().join("server.pid")).ok()?;
        serde_json::from_str(&raw).ok()
    }
    fn wait_for_lock(&self) -> Value {
        wait_until(|| self.server_lock()).expect("the server publishes its lock")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(pid) = self.server_lock().and_then(|l| l["pid"].as_i64()) {
            // SAFETY: signalling the test's own server process.
            unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
        }
    }
}

fn wait_until<T>(mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if let Some(found) = probe() {
            return Some(found);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

fn alive(pid: i64) -> bool {
    // SAFETY: signal 0 only checks that the process exists.
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

#[test]
fn launchers_share_one_server_that_outlives_a_client_and_stops_on_sigterm() {
    let f = Fixture::new("share");
    let mut first = Launcher::start(&f.state(), &f.repo(), &[]);
    let init = first.request(
        0,
        "initialize",
        json!({"protocolVersion": "2025-11-25", "capabilities": {}}),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], json!("codegraph"));
    assert_eq!(first.request(1, "ping", json!({}))["result"], json!({}));
    let lock = f.wait_for_lock();
    let server_pid = lock["pid"].as_i64().unwrap();
    assert_ne!(server_pid, first.child.id() as i64);
    assert_eq!(lock["version"], json!(env!("CARGO_PKG_VERSION")));

    // A second client joins the same server.
    let mut second = Launcher::start(&f.state(), &f.repo(), &[]);
    let call = second.request(
        2,
        "tools/call",
        json!({"name": "codegraph_explore", "arguments": {"projectPath": f.repo()}}),
    );
    assert_eq!(
        call["error"]["message"],
        json!("Unknown tool: codegraph_explore")
    );
    assert_eq!(f.server_lock().unwrap()["pid"], json!(server_pid));

    // The second client leaves; the server and the first client, which started it, carry on.
    assert_eq!(second.finish(), 0);
    let released = first.request(3, "codegraph/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    assert!(alive(server_pid));

    // Stop while the launcher that spawned the server still runs: the server removes its lock and socket and
    // exits, and is reaped rather than left a zombie a pid probe would take for live. The client is served
    // in-process from then on.
    // SAFETY: signalling the test's own server process.
    unsafe { libc::kill(server_pid as libc::pid_t, libc::SIGTERM) };
    assert!(
        wait_until(|| (!alive(server_pid)).then_some(())).is_some(),
        "the server exits"
    );
    assert!(f.server_lock().is_none());
    assert!(!f.state().join("server.sock").exists());
    let offline = first.request(4, "codegraph/releaseProject", json!({"root": f.repo()}));
    assert_eq!(
        offline["error"]["message"],
        json!("CodeGraph daemon unavailable")
    );
    assert_eq!(first.request(5, "ping", json!({}))["result"], json!({}));
    assert_eq!(first.finish(), 0);
}

#[test]
fn no_daemon_serves_the_session_directly_without_a_server() {
    let f = Fixture::new("direct");
    let mut direct = Launcher::start(&f.state(), &f.repo(), &[("CODEGRAPH_NO_DAEMON", "1")]);
    assert_eq!(direct.request(1, "ping", json!({}))["result"], json!({}));
    let released = direct.request(2, "codegraph/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    assert_eq!(direct.finish(), 0);
    assert!(!f.state().exists());
}
