//! `serve --mcp` end to end through the CLI's `serve_command`, with a fake tool: launch settings (the anchor
//! from `-p` or the working directory, `--focus`) reach the session and the tool. `worktree_hook` runs the
//! binary's `worktree-hook` command; `server_process` runs `serve --mcp` as hosts do, with the machine server;
//! `botlink` runs the binary's `botlink` operations against a machine server; `nav` runs the binary's `node`,
//! `files`, `callers`, `callees` and `impact` commands. `process_slot` coordinates process-spawning tests;
//! `stop_servers` cleans up discoverable detached servers. `affected_route` runs `affected --help` through `cli::run`.

mod affected_route;
mod botlink;
mod cli_support_resolve_project_path;
mod dispatch;
mod hold_slot;
mod index_commands;
mod install_check;
mod nav;
mod process_slot;
mod process_slot_tests;
mod server_process;
mod stop_servers;
mod stop_servers_tests;
mod version_binary;
mod worktree_hook;

use crate::process_slot::process_slot;
use serde_json::{json, Value};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use ::cli_support::glyphs_for_terminal;
use ::cli_host::serve_command;
use ::cli_support::ServeEnv;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolRegistry;
use ::server_core::protocol::ToolResult;
use ::shared::PROGRAM_NAME;

#[test]
fn rit_executable_hints_use_program_name_in_top_level_usage() {
    let _slot = process_slot(false);
    let out = Command::new(env!("CARGO_BIN_EXE_tessera"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        format!(
            "Usage: {PROGRAM_NAME} serve --mcp [--focus <dir>]... [-p <path>] | {PROGRAM_NAME} daemon [--stop] | {PROGRAM_NAME} \
             botlink ping|list|call|rpc | {PROGRAM_NAME} worktree-hook | {PROGRAM_NAME} builder | {PROGRAM_NAME} init|uninit|index|sync [path] \
             | {PROGRAM_NAME} node|files|callers|callees|impact [args]\n"
        )
    );
}

struct Echo;

impl Tool for Echo {
    fn name(&self) -> &str {
        "codegraph_explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "codegraph_explore", "description": "Echo.", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string", "description": "p"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text(
            json!({"projectPath": call.project_path, "focus": call.focus}).to_string(),
        ))
    }
}

/// A canonical temp dir holding a one-commit git repository at `repo/`, removed on drop.
struct Repo {
    dir: PathBuf,
}

impl Repo {
    fn new(tag: &str) -> Repo {
        let raw = std::env::temp_dir().join(format!("tessera-cli-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raw);
        std::fs::create_dir_all(raw.join("repo/src/app")).unwrap();
        let dir = std::fs::canonicalize(&raw).unwrap();
        std::fs::write(dir.join("repo/src/app/a.ts"), "export const a = 1;\n").unwrap();
        for a in [
            &["init", "-q"][..],
            &["add", "-A"],
            &["commit", "-q", "-m", "init"],
        ] {
            let ok = Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(a)
                .current_dir(dir.join("repo"))
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .unwrap()
                .success();
            assert!(ok);
        }
        Repo { dir }
    }
    fn repo(&self) -> PathBuf {
        self.dir.join("repo")
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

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
