//! CLI requests select their own index folder; MCP sessions keep the machine server's folder (rule 39).
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ::host_lock::writer::{read_index_identity_at_database, release_writer_lock_at_path, try_acquire_writer_lock_at_path_in};
use ::host_lock::writer::{WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::index::{build_project_index, IndexOptions};
use ::store::location::database_path;
use serde_json::{json, Value};

use crate::cli_server::Server;
use crate::fixture::{init_repo, TempDir};
use crate::process_slot::process_slot;

struct Fixture {
    temp: TempDir,
    root: PathBuf,
    locks: Vec<PathBuf>,
}

impl Fixture {
    fn new(custom: bool) -> Self {
        assert!(
            std::env::var_os("CODEGRAPH_DIR").is_none(),
            "run with CODEGRAPH_DIR unset: the index builds and the server's own data folder are read from it"
        );
        let temp = TempDir::new("cli-codegraph-dir");
        let root = init_repo(&temp.path.join("repo"));
        std::fs::write(root.join(".gitignore"), ".custom/\n").unwrap();
        if custom {
            // Two files only the `.custom` index holds, so its file count (3, with the repository's main.ts)
            // differs from the `.codegraph` index's (2: main.ts and default_only.ts).
            std::fs::write(root.join("custom_only.ts"), "export const customOnly = 1;\n").unwrap();
            std::fs::write(root.join("custom_two.ts"), "export const customTwo = 2;\n").unwrap();
            build(&root);
            std::fs::rename(root.join(".codegraph"), root.join(".custom")).unwrap();
            std::fs::remove_file(root.join("custom_only.ts")).unwrap();
            std::fs::remove_file(root.join("custom_two.ts")).unwrap();
        }
        std::fs::write(root.join("default_only.ts"), "export const defaultOnly = 1;\n").unwrap();
        build(&root);
        let mut locks = Vec::new();
        for folder in if custom { vec![".custom", ".codegraph"] } else { vec![".codegraph"] } {
            locks.push(hold(&root, folder, WRITER_LOCK_FILE));
        }
        Self { temp, root, locks }
    }

    fn start(&self) -> Server {
        self.start_with_folder(None)
    }

    fn start_with_folder(&self, folder: Option<&str>) -> Server {
        let server = Server::outside_root();
        // Start the detached server without opening either fixture index.
        let mut command = server.command(&self.temp.path);
        match folder {
            Some(folder) => command.env("CODEGRAPH_DIR", folder),
            None => command.env_remove("CODEGRAPH_DIR"),
        };
        let output = command.args(["status", "-j"]).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        server
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for lock in &self.locks {
            release_writer_lock_at_path(lock);
        }
    }
}

/// Takes `file` in `root`'s data folder `folder` for this process, stamped with that folder's database identity.
fn hold(root: &Path, folder: &str, file: &str) -> PathBuf {
    let db = root.join(folder).join(database_path(root).file_name().unwrap());
    let lock = db.with_file_name(file);
    let named = (folder != ".codegraph").then_some(folder);
    let held = try_acquire_writer_lock_at_path_in(root, &lock, "test-hold", named, || read_index_identity_at_database(&db));
    assert!(matches!(held, Ok(WriterAcquire::Acquired { .. })), "{held:?}");
    lock
}

fn build(root: &Path) {
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    let result = build_project_index(root, &database_path(root), &options, Duration::from_secs(30), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
}

fn cli(server: &Server, root: &Path, args: &[&str]) -> String {
    cli_with_folder(server, root, args, Some(".custom"))
}

fn cli_with_folder(server: &Server, root: &Path, args: &[&str], folder: Option<&str>) -> String {
    let mut command = server.command(root);
    match folder {
        Some(folder) => command.env("CODEGRAPH_DIR", folder),
        None => command.env_remove("CODEGRAPH_DIR"),
    };
    let output = command.args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn zit_unset_cli_folder_ignores_the_servers_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(false);
    let server = fixture.start_with_folder(Some(".srv"));
    let output = cli_with_folder(&server, &fixture.root, &["status", "-j"], None);
    let status: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(status["indexPath"], json!(fixture.root.join(".codegraph")), "{status}");
    assert_eq!(status["initialized"], true, "{status}");
    assert_eq!(status["fileCount"], 2, "{status}");
}

#[test]
#[ignore = "the tools lane opens a CLI tool call's root with SessionCall.cli_folder (Orc #22488); un-ignore when it lands"]
fn zit_tool_call_answers_from_cli_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    let answer = cli(&server, &fixture.root, &["explore", "customOnly"]);
    assert!(answer.contains("custom_only.ts"), "{answer}");
    assert!(!answer.contains("default_only.ts"), "{answer}");
}

#[test]
fn zit_status_uses_cli_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    let output = cli(&server, &fixture.root, &["status", "-j"]);
    let status: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(status["indexPath"], json!(fixture.root.join(".custom")), "{status}");
    assert_eq!(status["fileCount"], 3, "{status}");
}

#[test]
fn zit_files_uses_cli_folder() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    let files = cli(&server, &fixture.root, &["files"]);
    assert!(files.contains("custom_only.ts"), "{files}");
    assert!(!files.contains("default_only.ts"), "{files}");
}

#[test]
fn zit_status_missing_cli_folder_is_not_initialized() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(false);
    let server = fixture.start();
    let output = cli(&server, &fixture.root, &["status", "-j"]);
    let status: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(status["initialized"], false, "{status}");
    assert_eq!(status["indexPath"], json!(fixture.root.join(".custom")), "{status}");
}

#[test]
fn zit_mcp_keeps_server_folder_after_cli_override() {
    let _slot = process_slot(false);
    let fixture = Fixture::new(true);
    let server = fixture.start();
    cli(&server, &fixture.root, &["files"]);
    let lock: Value = serde_json::from_slice(&std::fs::read(server.state.join("server.pid")).unwrap()).unwrap();
    let mut writer = UnixStream::connect(lock["socketPath"].as_str().unwrap()).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    writeln!(writer, "{}", json!({"codegraph_client": 1, "pid": std::process::id(), "launchDir": fixture.root, "focus": [], "tools": ""})).unwrap();
    writeln!(writer, "{}", json!({"jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{"name":"codegraph_files", "arguments":{"projectPath":fixture.root, "format":"flat"}}})).unwrap();
    line.clear();
    reader.read_line(&mut line).unwrap();
    let answer: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(answer["id"], 1, "{answer}");
    assert_ne!(answer["result"]["isError"], true, "{answer}");
    let files = answer["result"]["content"][0]["text"].as_str().unwrap();
    assert!(files.contains("default_only.ts"), "{files}");
    assert!(!files.contains("custom_only.ts"), "{files}");
}

/// `status` reads the rebuild lock of the CLI's folder: this process (live, not the server) holding `rebuild.pid` in
/// `.custom` is a rebuild there, and holding it in `.codegraph` only is none.
#[test]
fn zit_status_reports_a_rebuild_in_the_cli_folder() {
    let _slot = process_slot(false);
    let mut fixture = Fixture::new(true);
    let server = fixture.start();
    let rebuild = |fixture: &Fixture| -> Value {
        let status: Value = serde_json::from_str(&cli(&server, &fixture.root, &["status", "-j"])).unwrap();
        status["rebuildInProgress"].clone()
    };
    let custom = hold(&fixture.root, ".custom", REBUILD_LOCK_FILE);
    fixture.locks.push(custom.clone());
    assert_eq!(rebuild(&fixture), true);
    release_writer_lock_at_path(&custom);
    let default = hold(&fixture.root, ".codegraph", REBUILD_LOCK_FILE);
    fixture.locks.push(default);
    assert_eq!(rebuild(&fixture), false);
}
