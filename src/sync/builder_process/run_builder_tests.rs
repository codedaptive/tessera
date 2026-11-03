use std::io::{Cursor, Write};
use std::process::{Child, Command};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

use super::state_lock::BUILDER_LOCK_FILE;
use super::{run_builder, BuilderProcessOptions};
use crate::server::lockfile::process_start_time;
use crate::sync::git::fake_git::temp_dir;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn messages(&self) -> Vec<Value> {
        let text = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        text.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    }
}

fn options(state_dir: &std::path::Path) -> BuilderProcessOptions {
    let mut options = BuilderProcessOptions::new(state_dir);
    options.service.log = Arc::new(|_: &str| {});
    options.exit_grace = Duration::from_secs(5);
    options
}

#[test]
fn a_closed_pipe_after_ready_exits_zero_and_lets_the_folder_go() {
    let dir = temp_dir("run-builder-closed");
    let out = Captured::default();
    let code = run_builder(Cursor::new(Vec::new()), out.clone(), options(&dir));
    assert_eq!(code, 0);
    assert_eq!(out.messages(), vec![json!({ "op": "ready", "pid": std::process::id() })]);
    assert!(!dir.join(BUILDER_LOCK_FILE).exists(), "builder.pid is removed on a clean exit");
}

#[test]
fn every_request_read_before_the_close_is_answered() {
    let dir = temp_dir("run-builder-requests");
    let out = Captured::default();
    let input = "{\"id\":1,\"op\":\"caughtUp\",\"root\":\"/nowhere\"}\n{\"id\":2,\"op\":\"nonsense\"}\nnot json\n";
    let code = run_builder(Cursor::new(input.as_bytes().to_vec()), out.clone(), options(&dir));
    assert_eq!(code, 0);
    let messages = out.messages();
    assert_eq!(messages[0]["op"], "ready");
    let reply = |id: u64| messages.iter().find(|m| m["id"] == id).cloned().unwrap_or(Value::Null);
    assert_eq!(reply(1), json!({ "id": 1, "ok": true }));
    assert_eq!(reply(2)["ok"], false);
    assert_eq!(reply(2)["errorName"], "Error");
    assert_eq!(messages.len(), 3, "the line with no id is only logged: {messages:?}");
}

struct Other(Child);

impl Drop for Other {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_folder_another_live_builder_holds_is_exit_two_with_nothing_written() {
    let dir = temp_dir("run-builder-busy");
    let other = Other(Command::new("sleep").arg("30").spawn().unwrap());
    let pid = other.0.id();
    let body = json!({ "pid": pid, "serverPid": 1, "startTime": process_start_time(pid) }).to_string();
    std::fs::write(dir.join(BUILDER_LOCK_FILE), &body).unwrap();
    let logged = Arc::new(Mutex::new(Vec::new()));
    let mut options = options(&dir);
    let sink = logged.clone();
    options.service.log = Arc::new(move |line: &str| sink.lock().unwrap().push(line.to_string()));
    let out = Captured::default();
    assert_eq!(run_builder(Cursor::new(Vec::new()), out.clone(), options), 2);
    assert!(out.messages().is_empty(), "no ready");
    assert!(logged.lock().unwrap().iter().any(|l| l.contains(&format!("pid {pid}"))));
    assert_eq!(std::fs::read_to_string(dir.join(BUILDER_LOCK_FILE)).unwrap(), body);
}

#[test]
fn a_state_folder_that_cannot_be_made_is_exit_two() {
    let dir = temp_dir("run-builder-no-folder");
    std::fs::write(dir.join("file"), "").unwrap();
    let out = Captured::default();
    assert_eq!(run_builder(Cursor::new(Vec::new()), out.clone(), options(&dir.join("file").join("state"))), 2);
    assert!(out.messages().is_empty());
}
