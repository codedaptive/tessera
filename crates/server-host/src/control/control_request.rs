//! One request on the codegraph CLI's control connection to the machine server.

use super::may_start_server;
use super::reply_outcome::reply_outcome;
use super::ControlFailure;
use crate::proxy::{reach_server, spawn_detached_server};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

/// The failure when the connection ends, or sends what is not JSON, before the request's reply.
const CLOSED_EARLY: &str = "the CodeGraph server closed the connection before answering";

/// The `result` of the request `method` with `params` and `id` on the machine server of `state_dir`, reaching or
/// starting it as a relay does (`reach_server`; an older server is stopped first, `may_start_server`, whose
/// notice goes to stderr). The hello is the CLI's control hello: `control: 1` and no `launchDir` key, so the
/// server makes a control session, and `tools: ""`, so the session has no allowlist whatever the server
/// process's `CODEGRAPH_MCP_TOOLS` says. The answer has no timeout. Err: `reply_outcome`'s, or `Failed` with why
/// the server could not be reached or started, or `CLOSED_EARLY`.
pub(super) fn control_request(state_dir: &Path, method: &str, id: &str, params: Value) -> Result<Value, ControlFailure> {
    let version = env!("CARGO_PKG_VERSION");
    let hello = json!({"codegraph_client": 1, "control": 1, "pid": std::process::id(), "hostPid": null, "tools": ""});
    let replace =
        |answered: bool| may_start_server(state_dir, version, answered, &|line: &str| eprintln!("{line}"));
    let stream = reach_server(state_dir, version, &hello.to_string(), &replace, &spawn_detached_server)
        .map_err(|failure| ControlFailure::Failed(failure.to_string()))?;
    let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    let reply = reply_with_id(BufReader::new(&stream), &stream, &request, id)
        .ok_or_else(|| ControlFailure::Failed(CLOSED_EARLY.to_string()))?;
    reply_outcome(reply)
}

/// Sends `request` on `writer`, then reads `reader` until the reply with `id`, skipping notifications and other
/// ids. None when the write fails, or the connection ends or sends what is not JSON before the reply.
fn reply_with_id(reader: impl BufRead, mut writer: impl Write, request: &Value, id: &str) -> Option<Value> {
    writeln!(writer, "{request}").and_then(|()| writer.flush()).ok()?;
    for line in reader.lines() {
        let reply = serde_json::from_str::<Value>(&line.ok()?).ok()?;
        if reply.get("id").and_then(Value::as_str) == Some(id) {
            return Some(reply);
        }
    }
    None
}
