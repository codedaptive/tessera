//! The builder service over JSON lines on a temp repository: `ensure` builds a fresh repository (`building`, then
//! `ready`); an edit reaches the store through the watcher and a queued `watch-sync` job, with the pending file
//! pushed as `freshness` meanwhile and no state pushed twice in a row; a second builder (another process) holds
//! nothing while the first owns `writer.pid`, and takes the root once `release` frees it. Every wait is on a message,
//! never a sleep.

use std::io::Write;
use std::path::Path;
use std::sync::{mpsc, Arc};

use serde_json::{json, Value};
use tessera::server::writer::{read_writer_lock, WRITER_LOCK_FILE};
use tessera::store::location::database_path;
use tessera::store::Store;
use tessera::sync::BuilderService;

use crate::builder_service_support::{in_process, options, JobLines, OtherBuilder, CHILD_STATE_DIR};
use crate::support::{temp_tree, write};

fn has_node(root: &Path, file: &str, name: &str) -> bool {
    let store = Store::open_reader(&database_path(root)).unwrap();
    store.nodes_by_file(file).unwrap().iter().any(|node| node.name == name)
}

#[test]
fn ensure_builds_a_fresh_repository_and_an_edit_reaches_the_store_through_a_queued_watch_sync() {
    let tree = temp_tree("builder-service");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));

    let first = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(first["result"], json!({ "kind": "building", "root": root }), "{first}");
    assert!(jobs.wait_ended_ok("cold-build", &root), "the cold build ran: {:?}", jobs.all());
    assert!(has_node(&repo, "src/a.rs", "a"));
    let ready = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(ready["result"], json!({ "kind": "ready", "root": root }), "{ready}");
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);

    write(&repo, "src/a.rs", "pub fn a() {}\npub fn a2() {}\n");
    let pending = |state: &Value| state["pendingFiles"].as_array().is_some_and(|files| files.contains(&json!("src/a.rs")));
    assert!(wire.wait_for(|seen| seen.iter().any(|m| m["op"] == "freshness" && pending(&m["state"]))), "the pending file is pushed");
    assert!(
        wire.wait_for(|seen| {
            let after: Vec<&Value> = seen.iter().skip_while(|m| !(m["op"] == "freshness" && pending(&m["state"]))).collect();
            after.iter().any(|m| m["op"] == "freshness" && m["state"]["pendingFiles"] == json!([]))
        }),
        "the sync clears it"
    );
    assert!(jobs.ended_ok("watch-sync", &root), "the edit went through a watch-sync job: {:?}", jobs.all());
    assert!(has_node(&repo, "src/a.rs", "a2"));

    let states = wire.freshness(&root);
    assert!(states.windows(2).all(|pair| pair[0] != pair[1]), "a state is never pushed twice in a row: {states:?}");
    assert!(states.iter().all(|s| s["watching"] == true && s["degradedReason"].is_null()));
    wire.close();
    serving.join().unwrap();
}

#[test]
fn a_second_builder_holds_nothing_while_the_first_owns_the_root_and_takes_it_once_released() {
    let tree = temp_tree("builder-service-two");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    let options = tessera::sync::IndexOptions::default();
    tessera::sync::index_repo(&repo, &store, &options, &mut tessera::sync::NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();

    let mut first = OtherBuilder::start(&tree.root.join("first-state"));
    assert_eq!(first.wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "ready");
    assert_eq!(first.wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    let owner = read_writer_lock(&repo, WRITER_LOCK_FILE).expect("the first builder holds writer.pid");
    assert_ne!(owner.pid, std::process::id());

    let (mut second, jobs, serving) = in_process(&tree.root.join("second-state"));
    assert_eq!(second.request("ensure", json!({ "projectPath": root }))["result"], json!({ "kind": "ready", "root": root }));
    assert_eq!(second.request("sync", json!({ "root": root }))["result"], json!({ "filesChanged": 0 }));
    assert!(second.wait_for(|seen| seen.iter().any(|m| m["op"] == "freshness" && m["state"]["watching"] == false)));
    assert!(!jobs.all().iter().any(|l| l.contains(" job start catch-up ") || l.contains(" job start sync ")));
    assert_eq!(read_writer_lock(&repo, WRITER_LOCK_FILE).map(|w| w.pid), Some(owner.pid), "the owner's record stays");

    assert_eq!(first.wire.request("release", json!({ "root": root }))["ok"], true);
    assert!(
        second.wait_for(|seen| seen.iter().any(|m| m["op"] == "freshness" && m["state"]["watching"] == true)),
        "the second builder takes the root over"
    );
    assert_eq!(second.request("caughtUp", json!({ "root": root }))["ok"], true);
    assert!(jobs.ended_ok("catch-up", &root));
    assert_eq!(read_writer_lock(&repo, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    second.close();
    serving.join().unwrap();
}

/// The first builder of the test above, in its own process: serves the request lines on stdin and writes its
/// messages to stdout until stdin closes. Does nothing when run without the state dir that test gives it.
#[test]
#[ignore = "the second process of a_second_builder_holds_nothing_while_the_first_owns_the_root_and_takes_it_once_released"]
fn second_process() {
    let Ok(state_dir) = std::env::var(CHILD_STATE_DIR) else { return };
    let (to_stdout, out) = mpsc::channel::<String>();
    let writer = std::thread::spawn(move || {
        let mut stdout = std::io::stdout();
        for line in out {
            let _ = stdout.write_all(line.as_bytes()).and_then(|()| stdout.flush());
        }
    });
    let (requests, inbox) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if requests.send(line).is_err() {
                return;
            }
        }
    });
    let service = BuilderService::start(options(Path::new(&state_dir), to_stdout, Arc::new(JobLines::default()))).unwrap();
    service.serve(inbox);
    drop(service);
    let _ = writer.join();
}

#[test]
fn scan_config_ensure_builds_without_the_root_excluded_files() {
    let tree = temp_tree("builder-service-scan-config");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    write(&repo, "gen/b.rs", "pub fn b() {}\n");
    write(&repo, "codegraph.json", r#"{"exclude":["gen/"]}"#);
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));

    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"], json!({ "kind": "building", "root": root }));
    assert!(jobs.wait_ended_ok("cold-build", &root), "the cold build ran: {:?}", jobs.all());
    assert!(has_node(&repo, "src/a.rs", "a"));
    assert!(!has_node(&repo, "gen/b.rs", "b"), "the builder's cold build follows the root's exclude");
    assert_eq!(wire.request("ensure", json!({ "projectPath": root }))["result"]["kind"], "ready");
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    write(&repo, "gen/b.rs", "pub fn b() {}\npub fn b2() {}\n");
    write(&repo, "src/a.rs", "pub fn a() {}\npub fn a2() {}\n");
    let pending = |state: &Value| {
        state["pendingFiles"]
            .as_array()
            .is_some_and(|files| files.contains(&json!("src/a.rs")))
    };
    assert!(wire.wait_for(|seen| {
        let after = seen
            .iter()
            .skip_while(|m| !(m["op"] == "freshness" && pending(&m["state"])));
        after.into_iter().any(|m| m["op"] == "freshness" && m["state"]["pendingFiles"] == json!([]))
    }));
    assert!(jobs.ended_ok("watch-sync", &root), "the configured watcher queued the sync: {:?}", jobs.all());
    assert!(has_node(&repo, "src/a.rs", "a2"));
    assert!(!has_node(&repo, "gen/b.rs", "b2"), "the watch-sync shares the cold build's scope");
    wire.close();
    serving.join().unwrap();
}
