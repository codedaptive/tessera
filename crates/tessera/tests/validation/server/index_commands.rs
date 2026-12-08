//! Pinned fork init/index path, schema-less repair, and maintenance command contracts.

use crate::process_slot::process_slot;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use ::shared::PROGRAM_NAME;
use ::shared::UNATTENDED_PROGRAM_NAME;
use ::store::location::database_path;
use ::store::Store;

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Project(PathBuf);
impl Project {
    fn new() -> Self {
        let raw = std::env::temp_dir().join(format!("tessera-cli-index-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&raw).unwrap();
        Self(std::fs::canonicalize(raw).unwrap())
    }
    fn source(&self, name: &str) { std::fs::write(self.0.join("a.py"), format!("def {name}():\n    return 1\n")).unwrap(); }
    fn run(&self, args: &[&str]) -> (i32, String) { run(&self.0, &self.0.join("state"), args) }
    fn init(&self) {
        self.source("alpha"); let r = self.run(&["init", "--yes"]);
        assert_eq!(r.0, 0, "{}", r.1);
        assert!(r.1.contains("Initialized in"), "{}", r.1);
    }
    fn names(&self) -> Vec<String> { names_at(&database_path(&self.0)) }
}
impl Drop for Project { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
/// The `a.py` names the store at `db` holds, read from that exact file.
fn names_at(db: &Path) -> Vec<String> {
    let store = Store::open_reader(db).unwrap();
    let names = store.nodes_by_file("a.py").unwrap().into_iter().map(|n| n.name).collect();
    store.close().unwrap(); names
}
fn run(cwd: &Path, state: &Path, args: &[&str]) -> (i32, String) {
    run_env(cwd, state, &[], args)
}
fn run_env(cwd: &Path, state: &Path, env: &[(&str, &str)], args: &[&str]) -> (i32, String) {
    let r = Command::new(env!("CARGO_BIN_EXE_ccting")).args(args).current_dir(cwd)
        .stdin(Stdio::null()).env("CODEGRAPH_STATE_DIR", state).env("CODEGRAPH_NO_DAEMON", "1")
        .env("CODEGRAPH_NO_WATCHDOG", "1").env("CODEGRAPH_PPID_POLL_MS", "0")
        .env("CODEGRAPH_NO_WATCH", "0").env("NO_COLOR", "1").env_remove("CODEGRAPH_DIR")
        .envs(env.iter().copied()).output().unwrap();
    (r.status.code().unwrap_or(-1), format!("{}{}", String::from_utf8_lossy(&r.stdout), String::from_utf8_lossy(&r.stderr)))
}

fn color_output(p: &Project, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ccting")).args(args).current_dir(&p.0)
        .stdin(Stdio::null()).env("CODEGRAPH_STATE_DIR", p.0.join("state"))
        .env("CODEGRAPH_NO_DAEMON", "1").env("CODEGRAPH_UNICODE", "1").env_remove("CODEGRAPH_ASCII")
        .env_remove("CODEGRAPH_DIR").env_remove("CI").env_remove("FORCE_COLOR").env_remove("NO_COLOR")
        .output().unwrap()
}

#[test]
fn validation_ansi_uninit_warning_and_no_color_override() {
    let _slot = process_slot(false);
    let p = Project::new();
    let plain = color_output(&p, &["--no-color", "uninit"]);
    assert!(plain.status.success());
    assert_eq!(String::from_utf8(plain.stdout).unwrap(), format!("⚠ CodeGraph is not initialized in {}\n", p.0.display()));
    let colored = color_output(&p, &["--color", "uninit"]);
    assert!(colored.status.success());
    assert_eq!(String::from_utf8(colored.stdout).unwrap(), format!("\x1b[33m⚠\x1b[0m CodeGraph is not initialized in {}\n", p.0.display()));
}

#[test]
fn validation_ansi_index_error_and_default_pipe() {
    let _slot = process_slot(false);
    let p = Project::new();
    let plain = color_output(&p, &["index"]);
    assert_eq!(plain.status.code(), Some(1));
    assert_eq!(String::from_utf8(plain.stderr).unwrap(), format!("✗ CodeGraph not initialized in {}\n", p.0.display()));
    let colored = color_output(&p, &["--color", "index"]);
    assert_eq!(colored.status.code(), Some(1));
    assert_eq!(String::from_utf8(colored.stderr).unwrap(), format!("\x1b[31m✗\x1b[0m CodeGraph not initialized in {}\n", p.0.display()));
}

#[test]
fn validation_ansi_daemon_info_and_no_color_override() {
    let _slot = process_slot(false);
    let p = Project::new();
    let plain = color_output(&p, &["--no-color", "daemon"]);
    assert!(plain.status.success());
    assert_eq!(String::from_utf8(plain.stdout).unwrap(), "ℹ No CodeGraph server running.\n");
    let colored = color_output(&p, &["--color", "daemon"]);
    assert!(colored.status.success());
    assert_eq!(String::from_utf8(colored.stdout).unwrap(), "\x1b[34mℹ\x1b[0m No CodeGraph server running.\n");
}

#[test]
fn validation_init_with_closed_stdin_builds_by_default_and_legacy_index_is_ignored() {
    let _slot = process_slot(false);
    for flags in [vec!["init", "--yes"], vec!["init", "-yi"]] {
        let p = Project::new(); p.source("alpha");
        let r = p.run(&flags); assert_eq!(r.0, 0, "{}", r.1);
        assert!(r.1.contains("Initialized in"), "{}", r.1);
        assert!(p.names().iter().any(|n| n == "alpha"));
        let again = p.run(&["init", "--yes"]); assert_eq!(again.0, 0);
        assert!(again.1.contains("Already initialized"));
        assert!(again.1.contains(&format!("\"{PROGRAM_NAME} index\"")));
    }
}

#[test]
fn validation_explicit_uninitialized_index_path_never_rebuilds_its_initialized_parent() {
    let _slot = process_slot(false);
    let p = Project::new(); p.init();
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let db = database_path(&p.0); let before = std::fs::metadata(&db).unwrap().modified().unwrap();
    let r = p.run(&["index", child.to_str().unwrap(), "--quiet"]);
    assert_eq!(r.0, 1, "{}", r.1);
    assert!(r.1.contains(&format!("not initialized in {}", child.display())), "{}", r.1);
    assert!(r.1.contains(p.0.to_str().unwrap()));
    assert_eq!(std::fs::metadata(db).unwrap().modified().unwrap(), before);
    assert!(!child.join(".codegraph").exists());
}

#[test]
fn validation_explicit_initialized_and_bare_index_rebuild_the_selected_project() {
    let _slot = process_slot(false);
    let p = Project::new(); p.init(); p.source("replacement");
    let r = p.run(&["index", p.0.to_str().unwrap(), "--quiet"]);
    assert_eq!(r, (0, String::new()));
    assert!(p.names().iter().any(|n| n == "replacement"));
    assert!(!p.names().iter().any(|n| n == "alpha"));
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run(&child, &p.0.join("state"), &["index", "--quiet"]);
    assert_eq!(r, (0, String::new()));
    assert!(!p.0.join(".codegraph/rebuild.pid").exists());
    assert!(!p.0.join(".codegraph/writer.pid").exists());
}

#[test]
fn validation_schema_less_ancestor_never_hijacks_cli_guidance_and_init_repairs_empty_file() {
    let _slot = process_slot(false);
    let p = Project::new(); p.source("alpha");
    let db = database_path(&p.0); std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, b"").unwrap();
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run(&child, &p.0.join("state"), &["index"]);
    assert_eq!(r.0, 1); assert!(r.1.contains(&format!("not initialized in {}", child.display())), "{}", r.1);
    assert!(r.1.contains(&format!("{PROGRAM_NAME} init")));
    assert!(!r.1.contains("no such table"));
    let r = p.run(&["init", "--yes"]); assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("without the codegraph schema"), "{}", r.1);
    assert!(!r.1.contains("Already initialized"));
    assert!(p.names().iter().any(|n| n == "alpha"));
}

#[test]
fn validation_init_refuses_foreign_file_without_modifying_it_and_refuses_filesystem_root() {
    let _slot = process_slot(false);
    let p = Project::new(); let db = database_path(&p.0);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap(); std::fs::write(&db, b"hello").unwrap();
    let r = p.run(&["init", "--yes"]); assert_eq!(r.0, 1);
    assert!(r.1.contains("is not a SQLite database"), "{}", r.1);
    assert_eq!(std::fs::read(db).unwrap(), b"hello");
    let r = p.run(&["init", "/", "--yes"]); assert_eq!(r.0, 1);
    assert!(r.1.contains("Refusing to initialize"), "{}", r.1);
    let r = p.run(&["index", "/", "--quiet"]); assert_eq!(r.0, 1);
    assert!(r.1.contains("the filesystem root"));
}

#[test]
fn validation_sync_updates_ancestor_and_uninit_cancels_or_removes_it() {
    let _slot = process_slot(false);
    let p = Project::new(); p.init(); p.source("updated");
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run(&child, &p.0.join("state"), &["sync"]); assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("Synced 1 changed files"), "{}", r.1);
    assert!(p.names().iter().any(|n| n == "updated"));
    let quiet = p.run(&["sync", "--quiet"]); assert_eq!(quiet, (0, String::new()));
    let cancelled = p.run(&["uninit"]); assert_eq!(cancelled.0, 0); assert!(cancelled.1.contains("Cancelled"));
    assert!(database_path(&p.0).is_file());
    let removed = run(&child, &p.0.join("state"), &["uninit", "--force"]);
    assert_eq!(removed.0, 0, "{}", removed.1); assert!(removed.1.contains("Removed CodeGraph from"));
    assert!(!p.0.join(".codegraph").exists());
    assert_eq!(p.run(&["sync", "-q"]), (1, String::new()));
    assert_eq!(p.run(&["uninit", "-f"]).0, 0);
}

#[test]
fn validation_a_tableless_sqlite_file_is_repaired_by_init_without_an_already_initialized_message() {
    let _slot = process_slot(false);
    let p = Project::new(); p.source("alpha"); let db = database_path(&p.0);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    rusqlite::Connection::open(&db).unwrap().execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;").unwrap();
    let r = p.run(&["init", "--yes"]);
    assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("without the codegraph schema"), "{}", r.1);
    assert!(!r.1.contains("Already initialized"));
    assert!(p.names().iter().any(|n| n == "alpha"));
}

#[cfg(unix)]
#[test]
fn validation_index_fences_then_requests_release_and_never_recreates_without_confirmation() {
    let _slot = process_slot(false);
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use ::server_host::daemon::ServerPaths;
    for released in [false, true] {
        let p = Project::new(); p.init(); p.source("replacement");
        let state = p.0.join("state"); std::fs::create_dir_all(&state).unwrap();
        let paths = ServerPaths::for_state_dir(&state).unwrap();
        let (socket, listener) = paths.sockets.iter().find_map(|path| UnixListener::bind(path).ok().map(|l| (path.clone(), l))).unwrap();
        let root = p.0.clone();
        let db_before = std::fs::read(database_path(&root)).unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
            writeln!(stream, "{}", serde_json::json!({"codegraph":"test", "pid":std::process::id(), "protocol":1})).unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new(); reader.read_line(&mut line).unwrap();
            let hello: serde_json::Value = serde_json::from_str(&line).unwrap();
            assert_eq!(hello["codegraph_client"], 1); assert!(hello.get("launchDir").is_none());
            line.clear(); reader.read_line(&mut line).unwrap();
            let request: serde_json::Value = serde_json::from_str(&line).unwrap();
            assert_eq!(request["method"], "codegraph/releaseProject");
            assert_eq!(request["params"]["root"], root.to_str().unwrap());
            assert!(root.join(".codegraph/rebuild.pid").is_file());
            assert!(!root.join(".codegraph/writer.pid").exists());
            writeln!(stream, "{}", serde_json::json!({"jsonrpc":"2.0","id":"release","result":{"released":released}})).unwrap();
        });
        let r = p.run(&["index", "--quiet"]);
        // Unblock the fixture if command admission failed before attempting the expected connection.
        drop(UnixStream::connect(&socket));
        server.join().unwrap(); let _ = std::fs::remove_file(&socket);
        if released { assert_eq!(r, (0, String::new())); assert!(p.names().iter().any(|n| n == "replacement")); }
        else {
            assert_eq!(r.0, 1); assert!(r.1.contains("did not confirm that it released"), "{}", r.1);
            assert!(r.1.contains(&format!("`{PROGRAM_NAME} daemon --stop`")));
            assert_eq!(std::fs::read(database_path(&p.0)).unwrap(), db_before);
        }
        assert!(!p.0.join(".codegraph/rebuild.pid").exists());
        assert!(!p.0.join(".codegraph/writer.pid").exists());
    }
}

#[test]
fn validation_init_offers_disabled_watch_hooks_on_both_paths_and_uninit_removes_only_its_blocks() {
    let _slot = process_slot(false);
    for already_initialized in [false, true] {
        let p = Project::new(); p.source("alpha");
        assert!(Command::new("git").args(["init", "-q"]).current_dir(&p.0).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").status().unwrap().success());
        let hook = p.0.join(".git/hooks/post-commit");
        std::fs::write(&hook, "#!/bin/sh\n# user hook\necho user\n").unwrap();
        if already_initialized { p.init(); }
        let output = Command::new(env!("CARGO_BIN_EXE_ccting")).args(["init", "--yes"]).current_dir(&p.0)
            .env("CODEGRAPH_STATE_DIR", p.0.join("state")).env("CODEGRAPH_NO_WATCH", "1")
            .env("CODEGRAPH_NO_WATCHDOG", "1").env("CODEGRAPH_PPID_POLL_MS", "0").stdin(Stdio::null()).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert!(output.status.success(), "{text}");
        assert!(text.contains("Installed git post-commit, post-merge, post-checkout hooks"), "{text}");
        assert_eq!(text.contains("Already initialized"), already_initialized);
        let installed = std::fs::read_to_string(&hook).unwrap();
        assert!(installed.contains("# user hook")); assert!(installed.contains(&format!("{UNATTENDED_PROGRAM_NAME} sync")));
        let removed = p.run(&["uninit", "--force"]); assert_eq!(removed.0, 0, "{}", removed.1);
        assert!(removed.1.contains("Removed git post-commit, post-merge, post-checkout sync hooks"));
        let remaining = std::fs::read_to_string(&hook).unwrap();
        assert!(remaining.contains("# user hook")); assert!(!remaining.contains(&format!("{UNATTENDED_PROGRAM_NAME} sync")));
    }
}

#[test]
fn validation_init_help_documents_yes_and_legacy_index() {
    let _slot = process_slot(false);
    let p = Project::new(); let r = p.run(&["init", "--help"]);
    assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("-y, --yes")); assert!(r.1.contains("-i, --index"));
}

#[cfg(unix)]
/// What a fake machine server saw of one `codegraph/releaseProject` request, and the project's lock files then.
struct ReleaseSeen { request: serde_json::Value, fence_held: bool, writer_held: bool }

#[cfg(unix)]
struct FakeServer { socket: PathBuf, handle: std::thread::JoinHandle<Option<ReleaseSeen>> }

#[cfg(unix)]
/// A machine server on `state` that declines index writes and answers one release request with `released`.
fn fake_release_server(state: &Path, root: &Path, released: bool) -> FakeServer {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;
    use ::server_host::daemon::ServerPaths;
    let paths = ServerPaths::for_state_dir(state).unwrap();
    let (socket, listener) = paths.sockets.iter()
        .find_map(|path| UnixListener::bind(path).ok().map(|l| (path.clone(), l))).unwrap();
    let root = root.to_path_buf();
    let handle = std::thread::spawn(move || -> Option<ReleaseSeen> {
        loop {
            let (mut stream, _) = listener.accept().ok()?;
            stream.set_read_timeout(Some(std::time::Duration::from_secs(2))).ok()?;
            writeln!(stream, "{}", serde_json::json!({"codegraph": "test", "pid": std::process::id(), "protocol": 1})).ok()?;
            let mut reader = BufReader::new(stream.try_clone().ok()?);
            let mut line = String::new();
            reader.read_line(&mut line).ok()?;
            if line.is_empty() { return None; }
            line.clear();
            reader.read_line(&mut line).ok()?;
            let request: serde_json::Value = serde_json::from_str(&line).ok()?;
            if request["method"] == "codegraph/indexWrite" {
                writeln!(stream, "{}", serde_json::json!({"jsonrpc": "2.0", "id": "sync", "result": {"routed": false, "reason": "the index builder is not running"}})).ok()?;
                continue;
            }
            if request["method"] == "codegraph/releaseProject" {
                let seen = ReleaseSeen {
                    request,
                    fence_held: root.join(".codegraph/rebuild.pid").is_file(),
                    writer_held: root.join(".codegraph/writer.pid").is_file(),
                };
                writeln!(stream, "{}", serde_json::json!({"jsonrpc": "2.0", "id": "release", "result": {"released": released}})).ok()?;
                return Some(seen);
            }
        }
    });
    FakeServer { socket, handle }
}

#[cfg(unix)]
impl FakeServer {
    /// The request the server saw, or None when the command never asked. Unblocks an accept nothing made.
    fn finish(self) -> Option<ReleaseSeen> {
        drop(std::os::unix::net::UnixStream::connect(&self.socket));
        let seen = self.handle.join().unwrap();
        let _ = std::fs::remove_file(&self.socket);
        seen
    }
}

#[cfg(unix)]
fn assert_no_locks(root: &Path) {
    assert!(!root.join(".codegraph/rebuild.pid").exists());
    assert!(!root.join(".codegraph/writer.pid").exists());
}

#[cfg(unix)]
#[test]
fn validation_recovery_cli_sync_requests_the_release_then_syncs_when_it_is_confirmed() {
    let _slot = process_slot(false);
    use std::os::unix::fs::MetadataExt;
    let p = Project::new(); p.init(); p.source("updated");
    let state = p.0.join("state"); std::fs::create_dir_all(&state).unwrap();
    let inode = std::fs::metadata(database_path(&p.0)).unwrap().ino();
    let server = fake_release_server(&state, &p.0, true);
    let r = p.run(&["sync"]);
    let seen = server.finish();
    assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("Synced 1 changed files"), "{}", r.1);
    let seen = seen.expect("sync never asked the server to release the project");
    assert_eq!(seen.request["method"], "codegraph/releaseProject");
    assert_eq!(seen.request["params"]["root"], p.0.to_str().unwrap());
    assert!(seen.fence_held && !seen.writer_held, "the fence is held and the writer not yet taken");
    assert_eq!(std::fs::metadata(database_path(&p.0)).unwrap().ino(), inode, "sync must not replace the index");
    assert!(p.names().iter().any(|n| n == "updated"));
    assert_no_locks(&p.0);
}

#[cfg(unix)]
#[test]
fn validation_recovery_cli_sync_fails_closed_when_the_release_is_not_confirmed() {
    let _slot = process_slot(false);
    let p = Project::new(); p.init(); p.source("updated");
    let state = p.0.join("state"); std::fs::create_dir_all(&state).unwrap();
    let db_before = std::fs::read(database_path(&p.0)).unwrap();
    let server = fake_release_server(&state, &p.0, false);
    let r = p.run(&["sync"]);
    let seen = server.finish();
    assert_eq!(r.0, 1, "{}", r.1);
    assert!(r.1.contains("did not confirm that it released"), "{}", r.1);
    assert!(r.1.contains(&format!("`{PROGRAM_NAME} daemon --stop`")), "{}", r.1);
    assert!(seen.is_some(), "sync never asked the server to release the project");
    assert_eq!(std::fs::read(database_path(&p.0)).unwrap(), db_before);
    assert!(!p.names().iter().any(|n| n == "updated"));
    assert_no_locks(&p.0);
}

#[cfg(unix)]
#[test]
fn validation_recovery_cli_sync_asks_for_the_release_before_refusing_a_live_foreign_writer() {
    let _slot = process_slot(false);
    let p = Project::new(); p.init();
    let state = p.0.join("state"); std::fs::create_dir_all(&state).unwrap();
    let writer = p.0.join(".codegraph/writer.pid");
    let record = "{\"pid\":1,\"mode\":\"builder\",\"startedAt\":1}\n";
    std::fs::write(&writer, record).unwrap();
    let server = fake_release_server(&state, &p.0, true);
    let r = p.run(&["sync"]);
    let seen = server.finish();
    assert_eq!(r.0, 1, "{}", r.1);
    assert!(r.1.contains("writer lock held by PID 1"), "{}", r.1);
    let seen = seen.expect("sync refused the live writer without asking the server to release the project");
    assert!(seen.fence_held, "the rebuild fence is taken before the release is requested");
    assert_eq!(std::fs::read_to_string(&writer).unwrap(), record, "a live holder's record is never removed");
    assert!(!p.0.join(".codegraph/rebuild.pid").exists());
}

/// A project whose next owner sync fails in resolution: `init` runs first, then call-edge inserts are refused and
/// a.py changes, so the sync has a call to resolve.
fn resolution_failing_project() -> Project {
    let p = Project::new();
    std::fs::write(p.0.join("a.py"), "def helper():\n    return 1\n\ndef run():\n    return helper()\n").unwrap();
    let r = p.run(&["init", "--yes"]);
    assert_eq!(r.0, 0, "{}", r.1);
    let db = database_path(&p.0);
    let kinds = Store::open_reader(&db).unwrap().edge_kind_counts().unwrap();
    assert!(kinds.iter().any(|(kind, n)| kind.as_str() == "calls" && *n > 0), "{kinds:?}");
    // Only resolution writes call edges, so refusing them fails the sync's resolution step and nothing else.
    rusqlite::Connection::open(&db).unwrap().execute_batch(
        "CREATE TRIGGER refuse_call_edges BEFORE INSERT ON edges WHEN NEW.kind = 'calls' \
         BEGIN SELECT RAISE(ABORT, 'refused by the fixture'); END;").unwrap();
    std::fs::write(p.0.join("a.py"), "def helper():\n    return 2\n\ndef run():\n    return helper()\n").unwrap();
    p
}

#[test]
fn validation_recovery_cli_sync_exits_one_when_the_owner_resolution_fails() {
    let _slot = process_slot(false);
    let p = resolution_failing_project();
    let r = p.run(&["sync"]);
    assert_eq!(r.0, 1, "{}", r.1);
    assert!(!r.1.is_empty(), "{}", r.1);
}

#[test]
fn validation_recovery_cli_sync_exits_one_when_the_owner_resolution_fails_quiet() {
    let _slot = process_slot(false);
    let p = resolution_failing_project();
    let r = p.run(&["sync", "--quiet"]);
    assert_eq!(r.0, 1, "{}", r.1);
    assert!(r.1.is_empty(), "{}", r.1);
}

#[test]
fn validation_recovery_cli_sync_refuses_a_live_writer_in_the_owner_data_directory() {
    let _slot = process_slot(false);
    let p = Project::new(); p.source("alpha");
    let state = p.0.join("state");
    let custom = [("CODEGRAPH_DIR", ".custom")];
    let r = run_env(&p.0, &state, &custom, &["init", "--yes"]);
    assert_eq!(r.0, 0, "{}", r.1);
    let writer = p.0.join(".custom").join("writer.pid");
    std::fs::write(&writer, "{\"pid\":1,\"mode\":\"builder\",\"startedAt\":1}\n").unwrap();
    let r = run_env(&p.0, &state, &custom, &["sync"]);
    assert_eq!(r.0, 1, "{}", r.1);
    assert!(r.1.contains("writer lock held by PID 1"), "{}", r.1);
    assert!(r.1.contains(&writer.display().to_string()), "{}", r.1);
}

#[test]
fn validation_selected_target_rebuild_from_a_child_writes_the_custom_target() {
    let _slot = process_slot(false);
    // The custom folder is selected once for the nearest project root, and the rebuild scans that root's files,
    // not the child folder the command ran from.
    let p = Project::new(); p.source("alpha");
    let state = p.0.join("state");
    let custom = [("CODEGRAPH_DIR", ".custom")];
    let r = run_env(&p.0, &state, &custom, &["init", "--yes"]);
    assert_eq!(r.0, 0, "{}", r.1);
    p.source("replacement");
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run_env(&child, &state, &custom, &["index", "--quiet"]);
    assert_eq!(r, (0, String::new()));
    assert!(!p.0.join(".codegraph").exists());
    let names = names_at(&p.0.join(".custom").join("tessera.db"));
    assert!(names.iter().any(|n| n == "replacement"), "{names:?}");
    assert!(!names.iter().any(|n| n == "alpha"), "{names:?}");
}

#[cfg(unix)]
#[test]
fn validation_selected_target_rebuild_then_sync_reuses_the_database_file() {
    let _slot = process_slot(false);
    use std::os::unix::fs::MetadataExt;
    let p = Project::new(); p.init(); p.source("replacement");
    let r = p.run(&["index", "--quiet"]);
    assert_eq!(r, (0, String::new()));
    let rebuilt = std::fs::metadata(database_path(&p.0)).unwrap().ino();
    p.source("updated");
    let r = p.run(&["sync"]);
    assert_eq!(r.0, 0, "{}", r.1);
    assert_eq!(std::fs::metadata(database_path(&p.0)).unwrap().ino(), rebuilt, "sync must reuse the file the rebuild wrote");
    assert!(p.names().iter().any(|n| n == "updated"));
    assert_no_locks(&p.0);
}
