//! A CLI control request opens an old index through the real server and builder.

#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ::server_core::projects::OpenProjects;
use ::server_host::builder::{BuilderOnDemand, ProjectBuilder};
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use ::store::{location::database_path, IndexCompletion, Store, StoreBatch};
use serde_json::{json, Value};

use super::fixture::{init_repo, TempDir};

fn request(writer: &mut UnixStream, reader: &mut BufReader<UnixStream>, id: u64, root: &Path) -> Value {
    writeln!(writer, "{}", json!({
        "jsonrpc": "2.0", "id": id, "method": "codegraph/cliCommand",
        "params": {"command": "callers", "args": ["missing_symbol", "--json"],
            "launchDir": root, "start": root,
            "glyphs": {"unicode": false, "colors": false, "clackUnicode": false}}
    })).unwrap();
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let reply: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(reply["id"], id, "{reply}");
    assert_eq!(reply["result"]["exitCode"], 0, "{reply}");
    serde_json::from_str(reply["result"]["stdout"].as_str().unwrap()).unwrap()
}

fn incomplete(answer: &Value) -> bool {
    answer["completeness"]["reasons"].as_array().unwrap().iter()
        .any(|reason| reason["kind"] == "incomplete-index")
}

#[test]
fn zit_cli_command_first_open_queues_one_catch_up() {
    let temp = TempDir::new("cli-first-open");
    let repo = init_repo(&temp.path.join("repo"));
    let state = temp.path.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    let files = [::shared::FileRecord {
        path: "src/app/main.ts".into(),
        content_hash: "old-hash".into(),
        language: ::shared::Language::Typescript,
        size: 20,
        modified_at: 1,
        indexed_at: 1,
        node_count: 0,
        errors: None,
        generated: Some(false),
    }];
    store.write_batch(&StoreBatch { files: &files, ..StoreBatch::default() }).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Unrecorded);
    assert_eq!(store.write_count().unwrap(), 0);
    store.close().unwrap();

    let launcher = temp.path.join("builder-launcher");
    symlink(Path::new(env!("CARGO_BIN_EXE_tessera")), temp.path.join("tessera-real")).unwrap();
    std::fs::write(&launcher, "#!/bin/sh\nexport CODEGRAPH_NO_WATCH=1\nexec \"$(dirname \"$0\")/tessera-real\" \"$@\"\n").unwrap();
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755)).unwrap();
    let builder = Arc::new(BuilderOnDemand::new(&launcher, &state));
    let releaser = builder.clone();
    let projects = OpenProjects::new(Arc::new(::tool_support::project::open_indexed_project), None)
        .with_release_hook(Arc::new(move |root: &Path| releaser.release(root)));
    let engine = Engine::new(::cli::registry::tool_registry(), projects).with_builder(builder.clone());
    let daemon = Daemon::start(&ServerPaths::for_state_dir(&state).unwrap(), engine, "test", None).unwrap();
    let mut writer = UnixStream::connect(&daemon.socket_path).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut hello = String::new();
    reader.read_line(&mut hello).unwrap();
    writeln!(writer, "{}", json!({"codegraph_client": 1, "pid": std::process::id(), "control": 1})).unwrap();

    let catch_up = format!(" job end catch-up {} ok", repo.display());
    let count = || std::fs::read_to_string(state.join("builder.log")).unwrap_or_default()
        .lines().filter(|line| line.ends_with(&catch_up)).count();
    let first = request(&mut writer, &mut reader, 1, &repo);
    // The builder writes the `job end` line after the job's commit, so an answer read between that commit and the
    // line is complete while the log shows no end. The before-sign check therefore runs only when the log shows no
    // end; that narrow window can still make it fail falsely.
    if count() == 0 {
        assert!(incomplete(&first), "first answer: {first}");
    }
    let deadline = Instant::now() + Duration::from_secs(60);
    while count() == 0 {
        assert!(Instant::now() < deadline, "first-open catch-up did not finish");
        // Poll the builder's catch-up end record; the deadline only guards a hang.
        std::thread::sleep(Duration::from_millis(25));
    }
    let second = request(&mut writer, &mut reader, 2, &repo);
    assert!(!incomplete(&second), "second answer: {second}");
    drop(writer);
    drop(reader);
    daemon.stop();
    builder.stop();
    assert_eq!(count(), 1, "two CLI requests must queue one catch-up");
}
