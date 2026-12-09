//! One request on the codegraph CLI's control connection to the machine server, handing over the progress reports
//! the server streams before the reply.

use super::reach_or_start_server;
use super::reply_outcome::reply_outcome;
use super::ControlFailure;
use ::builder::BuildProgress;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

/// The failure when the connection ends, or sends what is not JSON, before the request's reply.
const CLOSED_EARLY: &str = "the CodeGraph server closed the connection before answering";

/// The notification that carries a write's event, as the fork streams it before the reply.
const WRITE_EVENT: &str = "codegraph/indexWriteEvent";

/// The `result` of the request `method` with `params` and `id` on the machine server of `state_dir`, reaching or
/// starting it as every launcher does (`reach_or_start_server`, its notices on stderr when `print_notices`, and
/// nowhere otherwise), each progress report the server sends before the reply handed to `progress` in order
/// (`reply_with_progress`). The hello is the CLI's control hello: `control: 1` and no `launchDir` key, so the server
/// makes a control session, and `tools: ""`, so the session has no allowlist whatever the server process's
/// `CODEGRAPH_MCP_TOOLS` says. The answer has no timeout. Err: `reply_outcome`'s, or `Failed` with why the server
/// could not be reached or started, or `CLOSED_EARLY`.
pub(super) fn control_request_with_progress(
    state_dir: &Path,
    method: &str,
    id: &str,
    params: Value,
    print_notices: bool,
    progress: &mut dyn FnMut(BuildProgress),
) -> Result<Value, ControlFailure> {
    let version = env!("CARGO_PKG_VERSION");
    let hello = json!({"codegraph_client": 1, "control": 1, "pid": std::process::id(), "hostPid": null, "tools": ""});
    let stream = reach_or_start_server(state_dir, version, &hello.to_string(), print_notices)
        .map_err(|failure| ControlFailure::Failed(failure.to_string()))?;
    let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    let reply = reply_with_progress(BufReader::new(&stream), &stream, &request, id, progress)
        .ok_or_else(|| ControlFailure::Failed(CLOSED_EARLY.to_string()))?;
    reply_outcome(reply)
}

/// Sends `request` on `writer`, then reads `reader` until the reply with `id`. Each `codegraph/indexWriteEvent`
/// whose `params.event` is `{kind: "progress", progress}` with a `progress` that reads as a `BuildProgress` goes to
/// `progress` as it arrives; every other notification, event and id is skipped. None when the write fails, or the
/// connection ends or sends what is not JSON before the reply.
pub(super) fn reply_with_progress(
    reader: impl BufRead,
    mut writer: impl Write,
    request: &Value,
    id: &str,
    progress: &mut dyn FnMut(BuildProgress),
) -> Option<Value> {
    writeln!(writer, "{request}").and_then(|()| writer.flush()).ok()?;
    for line in reader.lines() {
        let message = serde_json::from_str::<Value>(&line.ok()?).ok()?;
        if message.get("id").and_then(Value::as_str) == Some(id) {
            return Some(message);
        }
        if let Some(report) = progress_report(&message) {
            progress(report);
        }
    }
    None
}

/// The progress report `message` carries, when it is a write event of kind `progress` that reads.
fn progress_report(message: &Value) -> Option<BuildProgress> {
    if message.get("method").and_then(Value::as_str) != Some(WRITE_EVENT) {
        return None;
    }
    let event = message.get("params")?.get("event")?;
    if event.get("kind").and_then(Value::as_str) != Some("progress") {
        return None;
    }
    serde_json::from_value(event.get("progress")?.clone()).ok()
}
