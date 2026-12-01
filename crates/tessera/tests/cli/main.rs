//! `serve --mcp` end to end through the CLI's `serve_command`, with a fake tool (`echo`) in a git repository
//! fixture (`repo`): launch settings (the anchor from `-p` or the working directory, `--focus`) reach the session
//! and the tool. `process_slot` coordinates the tests that start processes; `affected_route` runs `affected --help`
//! through `cli::run`; `partial_answer_sign` checks CLI answers in sparse folders (`explore`, `node` text and
//! `suspects` through the built binary and a machine server); `routed_tool_commands` runs those three through the
//! built binary; `project_seed` runs `project seed` through `project_command`, and `project_register` runs
//! `project register` through the built binary. The other tests that run the built binary are in
//! tests/validation/server, and
//! tests/validation/main.rs includes `process_slot`, `hold_slot`, `repo` and `echo` by path.

mod affected_route;
mod cli_support_resolve_project_path;
mod dispatch;
mod echo;
mod hold_slot;
mod partial_answer_sign;
mod process_slot;
mod process_slot_tests;
mod project_register;
mod project_seed;
mod repo;
mod routed_tool_commands;

use crate::echo::Echo;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use serde_json::{json, Value};
use std::io::Cursor;
use std::path::Path;
use ::cli_support::glyphs_for_terminal;
use ::cli_host::serve_command;
use ::cli_support::ServeEnv;
use ::server_core::protocol::ToolRegistry;

/// Serves `requests` (one JSON value per line) with `args` from `cwd`; returns the exit code and the replies.
fn serve(args: &[&str], cwd: &Path, requests: &[Value]) -> (i32, Vec<Value>, String) {
    serve_with_tools(args, cwd, None, requests)
}

/// `serve` with `tools_env` as the process's `CODEGRAPH_MCP_TOOLS`.
fn serve_with_tools(
    args: &[&str],
    cwd: &Path,
    tools_env: Option<&str>,
    requests: &[Value],
) -> (i32, Vec<Value>, String) {
    let input: String = requests.iter().map(|r| format!("{r}\n")).collect();
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(Echo));
    let out = SharedOut::default();
    let mut err = Vec::new();
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let env = ServeEnv {
        tools: tools_env.map(String::from),
        ..ServeEnv::default()
    };
    let code = serve_command(
        &args,
        cwd,
        registry,
        &env,
        false,
        Cursor::new(input),
        out.clone(),
        &mut err,
    );
    let text = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
    let replies = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    (code, replies, String::from_utf8(err).unwrap())
}

/// A stdout the test reads back once `serve_command` has returned.
#[derive(Clone, Default)]
struct SharedOut(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for SharedOut {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn call(id: u64, project_path: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": "codegraph_explore", "arguments": {"projectPath": project_path}}})
}

fn text(reply: &Value) -> String {
    reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn the_working_directory_anchors_the_session_and_the_focus_reaches_the_tool() {
    let _slot = process_slot(false);
    let r = Repo::new("cwd");
    let init = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}});
    let (code, replies, err) = serve(
        &["--mcp", "--focus", "src/", "--focus=lib", "--focus", "src"],
        &r.repo().join("src"),
        &[init, call(1, "app"), call(2, "/")],
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        replies[0]["result"]["serverInfo"]["name"],
        json!("codegraph")
    );
    let echoed: Value = serde_json::from_str(&text(&replies[1])).unwrap();
    assert_eq!(
        echoed,
        json!({"projectPath": r.repo().join("src/app"), "focus": ["src", "lib"]})
    );
    assert!(
        text(&replies[2]).contains(&format!("launched in, {},", r.repo().display())),
        "{}",
        text(&replies[2])
    );
}

#[test]
fn the_path_option_overrides_the_working_directory_as_the_launch_directory() {
    let _slot = process_slot(false);
    let r = Repo::new("path");
    let elsewhere = std::env::temp_dir();
    let (code, replies, _) = serve(
        &["--mcp", "-p", r.repo().to_str().unwrap()],
        &elsewhere,
        &[call(1, "src")],
    );
    assert_eq!(code, 0);
    let echoed: Value = serde_json::from_str(&text(&replies[0])).unwrap();
    assert_eq!(echoed["projectPath"], json!(r.repo().join("src")));
    assert_eq!(echoed["focus"], json!([]));
}

#[test]
fn a_whole_repository_focus_is_no_focus_and_too_many_focus_values_are_refused() {
    let _slot = process_slot(false);
    let r = Repo::new("focus");
    let (_, replies, _) = serve(
        &["--mcp", "--focus", "src", "--focus", "."],
        &r.repo(),
        &[call(1, "src")],
    );
    let echoed: Value = serde_json::from_str(&text(&replies[0])).unwrap();
    assert_eq!(echoed["focus"], json!([]));
    let mut many = vec!["--mcp"];
    for _ in 0..65 {
        many.extend(["--focus", "src"]);
    }
    let (code, replies, err) = serve(&many, &r.repo(), &[call(1, "src")]);
    assert_eq!(code, 1);
    assert!(replies.is_empty());
    assert_eq!(
        err,
        format!(
            "{} --focus was given 65 times; at most 64 are allowed\n",
            glyphs_for_terminal().err
        )
    );
}

#[test]
fn the_processs_tool_allowlist_decides_the_listing_and_refuses_what_it_leaves_out() {
    let _slot = process_slot(false);
    let r = Repo::new("tools");
    let list = json!({"jsonrpc": "2.0", "id": 0, "method": "tools/list"});
    let path = r.repo();
    let path = path.to_str().unwrap();
    let (_, replies, _) = serve_with_tools(&["--mcp"], &r.repo(), None, &[list.clone()]);
    assert_eq!(
        replies[0]["result"]["tools"][0]["name"],
        json!("codegraph_explore")
    );
    let (code, replies, err) =
        serve_with_tools(&["--mcp"], &r.repo(), Some("node"), &[list, call(1, path)]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(replies[0]["result"]["tools"], json!([]));
    assert_eq!(
        replies[1]["result"],
        json!({"content": [{"type": "text", "text": "Error: Tool codegraph_explore is disabled via CODEGRAPH_MCP_TOOLS"}], "isError": true})
    );
}
