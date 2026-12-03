//! Asking the machine server to run one tool for a CLI command.

use super::may_start_server;
use crate::proxy::{reach_server, spawn_detached_server};
use ::server_core::protocol::ToolResult;
use serde_json::{json, Map, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

/// The id of the one request a call sends.
const CALL_ID: &str = "cliToolCall";

/// The answer when the connection ends, or sends what is not JSON, before the call's reply.
const CLOSED_EARLY: &str = "the CodeGraph server closed the connection before answering";

/// The answer when the reply's `result` is not a tool answer.
const NOT_A_TOOL_RESULT: &str = "the CodeGraph server's answer is not a tool result";

/// Runs the tool `name` with `arguments` on the machine server of `state_dir`, reaching or starting it as a relay
/// does (`reach_server`; an older server is stopped first, `may_start_server`), for a command launched in
/// `launch_dir` that answers from the index at `index_root`. The hello is the CLI's control hello: `control: 1`
/// and no `launchDir` key, so the server makes a control session, and `tools: ""`, so the session has no
/// allowlist whatever the server process's `CODEGRAPH_MCP_TOOLS` says. One `codegraph/cliToolCall` request
/// follows; the answer has no timeout. Err is the sentence the command prints: why the server could not be
/// reached or started, the reply's error message, `CLOSED_EARLY` or `NOT_A_TOOL_RESULT`.
pub fn call_tool(
    state_dir: &Path,
    name: &str,
    arguments: Map<String, Value>,
    launch_dir: &Path,
    index_root: &Path,
) -> Result<ToolResult, String> {
    let version = env!("CARGO_PKG_VERSION");
    let hello = json!({"codegraph_client": 1, "control": 1, "pid": std::process::id(), "hostPid": null, "tools": ""});
    let replace =
        |answered: bool| may_start_server(state_dir, version, answered, &|line: &str| eprintln!("{line}"));
    let stream = reach_server(state_dir, version, &hello.to_string(), &replace, &spawn_detached_server)
        .map_err(|failure| failure.to_string())?;
    let params = json!({"name": name, "arguments": arguments, "launchDir": launch_dir, "indexRoot": index_root});
    let mut reply = tool_call_reply(BufReader::new(&stream), &stream, params).ok_or(CLOSED_EARLY)?;
    if let Some(error) = reply.get("error") {
        return Err(error["message"].as_str().unwrap_or_default().to_string());
    }
    serde_json::from_value(reply["result"].take()).map_err(|_| NOT_A_TOOL_RESULT.to_string())
}

/// Sends the `codegraph/cliToolCall` request with `params` on `writer`, then reads `reader` until the reply with
/// its id, skipping notifications and other ids. None when the write fails, or the connection ends or sends what
/// is not JSON before the reply.
fn tool_call_reply(reader: impl BufRead, mut writer: impl Write, params: Value) -> Option<Value> {
    let request = json!({"jsonrpc": "2.0", "id": CALL_ID, "method": "codegraph/cliToolCall", "params": params});
    writeln!(writer, "{request}").and_then(|()| writer.flush()).ok()?;
    for line in reader.lines() {
        let reply = serde_json::from_str::<Value>(&line.ok()?).ok()?;
        if reply.get("id").and_then(Value::as_str) == Some(CALL_ID) {
            return Some(reply);
        }
    }
    None
}
