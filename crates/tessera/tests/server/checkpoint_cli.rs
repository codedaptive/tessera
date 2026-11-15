//! `checkpoint [path] [--fresh] [-j]` over a real index (Orc #9634; server-cli-checkpoint hand-back): a synced tree
//! counts 0 pending and is fresh, one edit counts 1, a writer lock another process holds makes `--fresh` contention
//! that ends not fresh at its bound with nothing synced, and a store the count cannot read gives pending unknown.
//! The lock case runs the command in a child process of this test binary, so its fresh bounds and its server state
//! dir (one under the test's TempDir that holds no server, so `--fresh` finds no machine server to route to and
//! syncs in process) are that child's environment alone, and this process (holding the lock) is the other writer.

use std::path::Path;
use std::process::Command;

use ::cli_nav::checkpoint_command::checkpoint_command;
use ::cli_support::ASCII_GLYPHS;
use ::host_lock::writer::{
    read_index_identity_at_database, release_writer_lock_at_path, try_acquire_writer_lock_at_path, WriterAcquire,
    WRITER_LOCK_FILE,
};
use ::index::{build_project_index, IndexOptions};
use ::shared::git::canonical_with_missing_tail;
use ::store::location::database_path;
use serde_json::Value;

use crate::fixture::{init_repo, TempDir};

/// Set only for `checkpoint_child`: the project it runs `checkpoint --fresh -j` on.
const CHILD_ROOT: &str = "TESSERA_CHECKPOINT_CHILD_ROOT";

/// A git repository (`src/app/main.ts`, committed) indexed as `codegraph index` does, into its own `.codegraph`.
fn indexed(tag: &str) -> TempDir {
    let tmp = TempDir::new(tag);
    let root = init_repo(&tmp.path.join("repo"));
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    let built = build_project_index(&root, &database_path(&root), &options, std::time::Duration::from_secs(30), &mut |_| {}, None)
        .unwrap();
    assert!(built.success, "{built:?}");
    tmp
}

/// `checkpoint <args>` run in this process: exit code, stdout, stderr.
fn checkpoint(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = checkpoint_command(&args, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn json_line(out: &str) -> Value {
    serde_json::from_str(out.trim_end()).unwrap_or_else(|e| panic!("{e}: {out:?}"))
}

#[test]
fn rit_a_synced_tree_counts_no_file_pending_and_is_fresh() {
    let tmp = indexed("checkpoint-synced");
    let root = tmp.path.join("repo");
    let (code, out, err) = checkpoint(&["-j"], &root);
    assert_eq!(code, 0, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::from(0), Value::Bool(true)), "{cp}");
}

#[test]
fn rit_one_edited_file_counts_one_pending_and_is_not_fresh() {
    let tmp = indexed("checkpoint-edit");
    let root = tmp.path.join("repo");
    std::fs::write(root.join("src/app/main.ts"), "export const x = 2;\n").unwrap();
    let (code, out, err) = checkpoint(&["-j", root.to_str().unwrap()], &tmp.path);
    assert_eq!(code, 3, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::from(1), Value::Bool(false)), "{cp}");
}

#[test]
fn rit_a_store_the_count_cannot_read_gives_pending_unknown() {
    let tmp = indexed("checkpoint-unreadable");
    let root = tmp.path.join("repo");
    let connection = rusqlite::Connection::open(database_path(&root)).unwrap();
    connection.execute_batch("DROP TABLE files;").unwrap();
    drop(connection);
    let (code, out, err) = checkpoint(&["-j"], &root);
    assert_eq!(code, 3, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::Null, Value::Bool(false)), "{cp}");
}

/// The child's half: runs only in the child `rit_a_writer_lock_held_by_another_process_is_contention_to_the_bound`
/// spawns (a normal run returns at once), printing the command's exit code and its stdout line.
#[test]
#[ignore = "run only as the lock test's child process"]
fn checkpoint_child() {
    let Ok(root) = std::env::var(CHILD_ROOT) else { return };
    let (code, out, err) = checkpoint(&["--fresh", "-j"], Path::new(&root));
    println!("CHECKPOINT-EXIT {code}");
    println!("CHECKPOINT-OUT {}", out.trim_end());
    println!("CHECKPOINT-ERR {}", err.trim_end().replace('\n', " | "));
}

#[test]
fn rit_a_writer_lock_held_by_another_process_is_contention_to_the_bound() {
    let tmp = indexed("checkpoint-held");
    let root = tmp.path.join("repo");
    std::fs::write(root.join("src/app/main.ts"), "export const x = 3;\n").unwrap();
    // The lock `--fresh`'s in-process sync takes (sync_in_process.rs), taken here by this process.
    let db = canonical_with_missing_tail(&database_path(&root));
    let lock = db.with_file_name(WRITER_LOCK_FILE);
    let held = try_acquire_writer_lock_at_path(&root, &lock, "test-hold", || read_index_identity_at_database(&db));
    assert!(matches!(held, Ok(WriterAcquire::Acquired { .. })), "{held:?}");

    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "checkpoint_cli::checkpoint_child", "--ignored", "--nocapture", "-q", "--test-threads=1"])
        .env(CHILD_ROOT, &root)
        .env("CODEGRAPH_STATE_DIR", tmp.path.join("state"))
        .env("CODEGRAPH_FRESH_TIMEOUT_MS", "300")
        .env("CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS", "0")
        .output()
        .expect("child runs");
    release_writer_lock_at_path(&lock);
    let stdout = String::from_utf8_lossy(&child.stdout).into_owned();
    assert!(child.status.success(), "{stdout}{}", String::from_utf8_lossy(&child.stderr));
    let line = |tag: &str| stdout.lines().find_map(|l| l.strip_prefix(tag)).unwrap_or_else(|| panic!("{tag}: {stdout}"));
    assert_eq!(line("CHECKPOINT-EXIT "), "3", "{stdout}");
    let cp = json_line(line("CHECKPOINT-OUT "));
    assert_eq!(cp["fresh"], Value::Bool(false), "{cp}");
    assert_eq!(cp["timedOut"], Value::Bool(true), "contention retries to the bound: {cp}");
    assert_eq!(cp["pending"], Value::from(1), "no sync ran under the held lock: {cp}");
    assert!(cp.get("syncError").is_none(), "contention is not a failed sync: {cp}");
}
