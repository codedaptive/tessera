//! `serve --mcp` in direct mode (`cli::serve_direct`) with the tools lane's registry over a real index: a
//! repository indexed by sync's `index_repo`, its `codegraph_status` and `codegraph_files` answered from that
//! index over a pipe, with the index builder this binary runs (`tessera builder`) started by the first call and
//! stopped when the session ends.

use super::fixture::{init_repo, TempDir};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use ::cli_host::serve_direct;
use ::cli_support::ServeEnv;
use ::store::location::database_path;
use ::store::Store;
use ::index::index_repo;
use ::index::IndexOptions;
use ::cli::registry::tool_registry;
use ::search::search::corpus::SearchWriter;

/// A committed repository at `dir` holding `src/app/main.ts` and `src/lib.rs`, indexed with its search sidecar.
fn indexed_repo(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src/lib.rs"),
        "pub fn area(r: f64) -> f64 { r * r }\n",
    )
    .unwrap();
    let repo = init_repo(dir);
    let db = database_path(&repo);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    let options = IndexOptions {
        threads: 1,
        ..IndexOptions::default()
    };
    let result = index_repo(&repo, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
    assert!(result.success);
    store.close().unwrap();
    repo
}

/// One direct session on a thread, its stdio two pipes.
struct Session {
    to_server: Option<std::io::PipeWriter>,
    from_server: BufReader<std::io::PipeReader>,
    server: Option<std::thread::JoinHandle<std::io::Result<()>>>,
}

impl Session {
    fn start(launch_dir: &Path, env: ServeEnv) -> Session {
        let (server_in, to_server) = std::io::pipe().unwrap();
        let (from_server, server_out) = std::io::pipe().unwrap();
        let launch_dir = launch_dir.to_path_buf();
        let server = std::thread::spawn(move || {
            serve_direct(
                &launch_dir,
                &[],
                tool_registry(),
                &env,
                BufReader::new(server_in),
                server_out,
            )
        });
        Session {
            to_server: Some(to_server),
            from_server: BufReader::new(from_server),
            server: Some(server),
        }
    }

    fn call_text(&mut self, id: u64, tool: &str, arguments: Value) -> String {
        let params = json!({"name": tool, "arguments": arguments});
        let line = json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": params});
        writeln!(self.to_server.as_mut().unwrap(), "{line}").unwrap();
        let mut answer = String::new();
        self.from_server.read_line(&mut answer).unwrap();
        let reply: Value = serde_json::from_str(&answer).unwrap();
        assert_eq!(reply["id"], json!(id), "{reply}");
        assert_eq!(reply["result"]["isError"], Value::Null, "{reply}");
        reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string()
    }

    /// Closes the session's stdin and waits for `serve_direct` to return.
    fn close(mut self) {
        drop(self.to_server.take());
        let ended = self.server.take().unwrap().join().unwrap();
        assert!(ended.is_ok(), "{ended:?}");
    }
}

// slow: under machine load, waiting for the exiting builder to remove builder.pid can exceed 5 s.
#[test]
fn rit_a_direct_session_answers_status_and_files_from_the_index_with_the_builder_running() {
    // Hang guard under machine load, not a shutdown-time bound under test.
    const BUILDER_EXIT_HANG_GUARD: Duration = Duration::from_secs(60);

    let tmp = TempDir::new("serve-real");
    let repo = indexed_repo(&tmp.path.join("repo"));
    let state = tmp.path.join("state");
    let env = ServeEnv {
        state_dir: Some(state.display().to_string()),
        no_watchdog: Some("1".into()),
        builder_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_tessera"))),
        ..ServeEnv::default()
    };
    let mut session = Session::start(&repo, env);

    let status = session.call_text(1, "codegraph_status", json!({"projectPath": repo}));
    assert!(status.starts_with("**CodeGraph Status**\n"), "{status}");
    assert!(status.contains("\n**Files indexed:** 2\n"), "{status}");

    let files = session.call_text(
        2,
        "codegraph_files",
        json!({"projectPath": repo, "format": "flat"}),
    );
    assert!(files.starts_with("**Files (2)**\n"), "{files}");
    assert!(files.contains("- src/app/main.ts ("), "{files}");
    assert!(files.contains("- src/lib.rs ("), "{files}");

    // The first call started this process's builder: it holds the state dir for this server.
    let lock = std::fs::read_to_string(state.join("builder.pid")).expect("a running builder");
    let lock: Value = serde_json::from_str(&lock).unwrap();
    assert_eq!(lock["serverPid"], json!(std::process::id()), "{lock}");

    // The session's end stops the builder, which removes builder.pid as it exits; observe the file's removal.
    session.close();
    let deadline = Instant::now() + BUILDER_EXIT_HANG_GUARD;
    while state.join("builder.pid").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        !state.join("builder.pid").exists(),
        "the builder still runs"
    );
}

#[test]
fn rit_maintenance_record_is_absent_from_real_tool_answers() {
    // A hang guard only: the session should answer without waiting for a timer.
    let (done, completed) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let tmp = TempDir::new("serve-real-maintenance-private");
        let repo = indexed_repo(&tmp.path.join("repo"));
        let state = tmp.path.join("state");
        std::fs::create_dir_all(&state).unwrap();
        let record = concat!(
            "{\"startedAt\":1,\"finishedAt\":2,\"steps\":[{\"step\":\"distinctive_maintenance_step\",",
            "\"root\":null,\"outcome\":{\"failed\":\"distinctive_step_failure\"}}],",
            "\"error\":\"distinctive_window_error\"}\n"
        );
        std::fs::write(state.join("maintenance.jsonl"), record).unwrap();
        std::fs::write(repo.join("maintenance.jsonl"), record).unwrap();
        let env = ServeEnv {
            state_dir: Some(state.display().to_string()),
            no_watchdog: Some("1".into()),
            ..ServeEnv::default()
        };
        let mut session = Session::start(&repo, env);
        let requests = [
            ("tools/list", json!({})),
            ("tools/call", json!({"name":"codegraph_status", "arguments":{"projectPath":repo}})),
            ("tools/call", json!({"name":"codegraph_files", "arguments":{"projectPath":repo, "format":"flat"}})),
        ];
        for (index, (method, params)) in requests.into_iter().enumerate() {
            let id = index + 1;
            let request = json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params});
            writeln!(session.to_server.as_mut().unwrap(), "{request}").unwrap();
            let mut line = String::new();
            session.from_server.read_line(&mut line).unwrap();
            let answer: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(answer["id"], json!(id), "{answer}");
            assert!(answer["result"].is_object(), "{answer}");
            assert!(answer["error"].is_null(), "{answer}");
            assert_ne!(answer["result"]["isError"], json!(true), "{answer}");
            if method == "tools/list" {
                let tools = answer["result"]["tools"].as_array().unwrap();
                assert!(!tools.is_empty(), "{answer}");
            } else {
                assert!(answer["result"]["content"][0]["text"].is_string(), "{answer}");
            }
            for secret in ["distinctive_maintenance_step", "distinctive_step_failure", "distinctive_window_error"] {
                assert!(!line.contains(secret), "record leaked in {line}");
            }
        }
        session.close();
        done.send(()).unwrap();
    });
    completed.recv_timeout(Duration::from_secs(60)).expect("session did not finish");
    worker.join().unwrap();
}

#[test]
fn rit_without_a_builder_a_direct_session_still_answers_from_the_index() {
    let tmp = TempDir::new("serve-real-nobuilder");
    let repo = indexed_repo(&tmp.path.join("repo"));
    let env = ServeEnv {
        no_watchdog: Some("1".into()),
        ..ServeEnv::default()
    };
    let mut session = Session::start(&repo.join("src"), env);
    let status = session.call_text(1, "codegraph_status", json!({"projectPath": repo}));
    assert!(status.contains("\n**Files indexed:** 2\n"), "{status}");
    session.close();
}
