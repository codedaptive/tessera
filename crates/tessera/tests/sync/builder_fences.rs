//! The builder's rebuild fences over JSON lines: `fence` takes the root's `rebuild.pid`, `drain` and `unfence`
//! answer once the root's jobs are done, and `unfence` lets the lock go; another live process's `rebuild.pid`
//! refuses the fence; a `null` kind and a relative root are refused with the fork's messages (4fdda779
//! fences.ts, service.ts:121-126); `ensure` of a fenced, indexed root answers `building` and opens nothing.

use std::path::Path;
use std::process::{Child, Command};

use serde_json::{json, Value};
use ::host_lock::writer::{read_writer_lock, writer_pid_path, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::store::location::database_path;
use ::store::Store;

use crate::builder_service_support::in_process;
use crate::support::{temp_tree, write};

/// Another live process (a `sleep`) standing in for another rebuild of a root, killed when dropped.
struct OtherProcess(Child);

impl OtherProcess {
    fn start() -> OtherProcess {
        OtherProcess(Command::new("sleep").arg("600").spawn().unwrap())
    }

    /// Writes its record into `rebuild.pid` of `root`, as that process would have taken the lock.
    fn holds_rebuild(&self, root: &Path) {
        let path = writer_pid_path(root, REBUILD_LOCK_FILE);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, format!("{{\"pid\":{},\"mode\":\"direct\",\"startedAt\":1}}\n", self.0.id())).unwrap();
    }
}

impl Drop for OtherProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The `{ ok, error, errorName }` of a reply.
fn outcome(reply: &Value) -> (Value, Value, Value) {
    (reply["ok"].clone(), reply["error"].clone(), reply["errorName"].clone())
}

// Fork fences.ts:128-145, 155-210; service.ts:121-126.
#[test]
fn rit_fence_drain_and_unfence_round_trip_takes_and_releases_rebuild_pid() {
    let tree = temp_tree("builder-fences-round-trip");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, _jobs, serving) = in_process(&tree.root.join("state"));
    assert_eq!(outcome(&wire.request("fence", json!({ "root": root }))), (json!(true), Value::Null, Value::Null));
    assert_eq!(read_writer_lock(&repo, REBUILD_LOCK_FILE).unwrap().pid, std::process::id());
    let again = wire.request("fence", json!({ "root": root, "kind": "release" }));
    assert_eq!(outcome(&again), (json!(false), json!("Another index rebuild is already in progress."), json!("Error")));
    assert_eq!(wire.request("drain", json!({ "root": root }))["ok"], true);
    assert_eq!(wire.request("unfence", json!({ "root": root }))["ok"], true);
    assert_eq!(read_writer_lock(&repo, REBUILD_LOCK_FILE), None);
    wire.close();
    serving.join().unwrap();
}

// Fork fences.ts:137.
#[test]
fn rit_fence_is_refused_while_another_live_process_holds_rebuild_pid() {
    let tree = temp_tree("builder-fences-foreign");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let other = OtherProcess::start();
    other.holds_rebuild(&repo);
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, _jobs, serving) = in_process(&tree.root.join("state"));
    let refused = wire.request("fence", json!({ "root": root }));
    assert_eq!(outcome(&refused), (json!(false), json!("Another index rebuild is already in progress."), json!("Error")));
    assert_eq!(read_writer_lock(&repo, REBUILD_LOCK_FILE).unwrap().pid, other.0.id());
    wire.close();
    serving.join().unwrap();
}

// Fork fences.ts:45-50: a present null is not an absent kind.
#[test]
fn fence_with_a_null_kind_is_refused() {
    let tree = temp_tree("builder-fences-null");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, _jobs, serving) = in_process(&tree.root.join("state"));
    let refused = wire.request("fence", json!({ "root": root, "kind": null }));
    assert_eq!(outcome(&refused), (json!(false), json!("unknown fence kind: null"), json!("Error")));
    assert_eq!(read_writer_lock(&repo, REBUILD_LOCK_FILE), None);
    wire.close();
    serving.join().unwrap();
}

// Fork service.ts:121-126: every fence op refuses a relative root, before the kind is read.
#[test]
fn fence_drain_and_unfence_refuse_a_relative_root() {
    let tree = temp_tree("builder-fences-relative");
    let (mut wire, _jobs, serving) = in_process(&tree.root.join("state"));
    for (op, fields) in [
        ("fence", json!({ "root": "repo", "kind": "bogus" })),
        ("drain", json!({ "root": "repo" })),
        ("unfence", json!({ "root": "repo" })),
    ] {
        let refused = wire.request(op, fields);
        assert_eq!(
            outcome(&refused),
            (json!(false), json!("the root must be an absolute path: repo"), json!("Error")),
            "{op}"
        );
    }
    wire.close();
    serving.join().unwrap();
}

// Fork holder.ts:216-224; worktree-lifecycle/seed.ts:1033.
#[test]
fn rit_fenced_indexed_ensure_answers_building_without_opening() {
    let tree = temp_tree("builder-fences-indexed-ensure");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    Store::open_writer(&database_path(&repo)).unwrap().close().unwrap();
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    assert_eq!(wire.request("fence", json!({ "root": root }))["ok"], true);
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["result"], json!({ "kind": "building", "root": root }));
    assert_eq!(wire.request("unfence", json!({ "root": root }))["ok"], true);
    wire.close();
    serving.join().unwrap();
    assert!(jobs.all().iter().all(|line| !line.contains(" job start open ")), "{:?}", jobs.all());
    assert_eq!(read_writer_lock(&repo, WRITER_LOCK_FILE), None, "writer.pid is not taken");
}
