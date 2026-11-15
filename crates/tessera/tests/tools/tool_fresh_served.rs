//! `fresh: true` over the real fresh-sync path (tools-fresh hand-back, "Nagatha's tests"): `serve --mcp` in direct mode
//! (`cli_host::serve_direct`) with the tools' registry and the index builder this binary runs (`tessera builder`), on a
//! committed git repository indexed by `index_repo` (`BlastRepo`). A file edited after the index is synced by the builder through
//! the session's `BuilderFreshSync` before `codegraph_files` answers: the answer holds the new file and ends
//! `pending=0 fresh=yes`.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

use serde_json::{json, Value};
use ::cli::registry::tool_registry;
use ::cli_host::serve_direct;
use ::cli_support::ServeEnv;

use crate::blast_repo::BlastRepo;
use crate::tool_status_changes::status_calls::status_calls;

/// A committed repository holding `src/a.rs`, indexed.
fn indexed_git_repo(label: &str) -> BlastRepo {
    let repo = BlastRepo::new(label);
    repo.write("src/a.rs", "pub fn a() {}\n");
    repo.commit("a");
    repo.index();
    repo
}

/// Sends one `tools/call` on the session's stdin and returns the answer's text.
fn call_text(to_server: &mut std::io::PipeWriter, from_server: &mut impl BufRead, id: u64, tool: &str, arguments: Value) -> String {
    let line = json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": tool, "arguments": arguments}});
    writeln!(to_server, "{line}").unwrap();
    let mut answer = String::new();
    from_server.read_line(&mut answer).unwrap();
    let reply: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(reply["id"], json!(id), "{reply}");
    assert_ne!(reply["result"]["isError"], json!(true), "{reply}");
    reply["result"]["content"][0]["text"].as_str().unwrap().to_string()
}

#[test]
fn rit_tools_fresh_through_the_real_builder_syncs_an_edit_before_the_answer() {
    let repo = indexed_git_repo("fresh-served");
    // The session runs in this process, and its shutdown (`serve_direct`'s `Engine::stop`) ends every status
    // measurement in it; holding the status lock keeps that shutdown from cutting a status test's count short.
    let _status = status_calls();
    let state: PathBuf = repo.root.parent().unwrap().join("state");
    let env = ServeEnv {
        state_dir: Some(state.display().to_string()),
        no_watchdog: Some("1".into()),
        builder_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_tessera"))),
        ..ServeEnv::default()
    };
    let (server_in, mut to_server) = std::io::pipe().unwrap();
    let (from_server, server_out) = std::io::pipe().unwrap();
    let launch = repo.root.clone();
    let server = std::thread::spawn(move || {
        serve_direct(&launch, &[], tool_registry(), &env, BufReader::new(server_in), server_out)
    });
    let mut from_server = BufReader::new(from_server);

    // The first call starts the builder and has it hold the root; the index is already current.
    let before = call_text(&mut to_server, &mut from_server, 1, "codegraph_files", json!({"projectPath": repo.root, "format": "flat"}));
    assert!(before.starts_with("**Files (1)**\n"), "{before}");

    repo.write("src/b.rs", "pub fn b() {}\n");
    let text = call_text(
        &mut to_server,
        &mut from_server,
        2,
        "codegraph_files",
        json!({"projectPath": repo.root, "format": "flat", "fresh": true}),
    );
    assert!(text.starts_with("**Files (2)**\n"), "the builder synced the edit before the answer: {text}");
    assert!(text.contains("- src/b.rs ("), "{text}");
    let footer = text.lines().last().unwrap();
    assert!(footer.starts_with("Checkpoint: "), "{text}");
    assert!(footer.ends_with(" pending=0 fresh=yes"), "{text}");

    drop(to_server);
    assert!(server.join().unwrap().is_ok());
}
