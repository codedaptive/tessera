//! The builder service over JSON lines on a temp repository: `ensure` builds a fresh repository (`building`, then
//! `ready`); an edit reaches the store through the watcher and a queued `watch-sync` job, with any pending file
//! pushed as `freshness` cleared afterward and no state pushed twice in a row; a second builder (another process) holds
//! nothing while the first owns `writer.pid`, and takes the root once `release` frees it; a maintenance window
//! queued before a sync lets the sync run first and still answers its five steps in order. Waits observe a message,
//! an event, or the queue state; elapsed time alone never proves work happened.

use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path;
use ::store::Store;
use ::builder::BuilderRequest;
use ::builder::BuilderService;
use ::builder::JobKind;
use ::builder::MaintenanceReport;
use ::builder::QueueState;
use ::builder::StepOutcome;
use ::builder::MAINTENANCE_ROOT;

use crate::builder_service_support::{in_process, options, JobLines, OtherBuilder, Wire, CHILD_STATE_DIR};
use crate::support::{temp_tree, write};

/// Hang guard for queue and maintenance observations, independent of file-event delivery.
const LONG: Duration = Duration::from_secs(60);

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
    wait_for_watch_edit(&mut wire, &jobs, &root, &repo);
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
    let options = ::index::IndexOptions::default();
    ::index::index_repo(&repo, &store, &options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap();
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
    wait_for_watch_edit(&mut wire, &jobs, &root, &repo);
    assert!(jobs.ended_ok("watch-sync", &root), "the configured watcher queued the sync: {:?}", jobs.all());
    assert!(has_node(&repo, "src/a.rs", "a2"));
    assert!(!has_node(&repo, "gen/b.rs", "b2"), "the watch-sync shares the cold build's scope");
    wire.close();
    serving.join().unwrap();
}

/// A dropped OS history can request a full rescan without naming `src/a.rs`, so only by-name pushes need clearing.
/// Job lines wake the store check even when that full rescan leaves freshness unchanged.
fn wait_for_watch_edit(wire: &mut Wire, jobs: &JobLines, root: &str, repo: &Path) {
    let end = format!(" job end watch-sync {root} ok");
    assert!(
        jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&end)) && has_node(repo, "src/a.rs", "a2")),
        "the edit reaches the store through a watch-sync job: {:?}", jobs.all()
    );
    // Read pushes already sent before this reply; caughtUp does not request a sync of the edit.
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    assert!(wire.wait_for(|seen| {
        seen.iter().rev().find(|m| m["op"] == "freshness" && m["state"]["root"] == root)
            .is_some_and(|m| m["state"]["pendingFiles"] == json!([]))
    }), "pendingFiles ends empty");
    let states = wire.freshness(root);
    // Both live-edit tests share this conditional because OS history can request a rescan without named paths.
    // Deterministic proofs: builder's a_named_watch_change_pushes_pending_then_cleared_after_commit and
    // watch-sync's push_changes_keeps_named_paths_pending_until_the_covering_sync_commits.
    for (at, state) in states.iter().enumerate() {
        if state["pendingFiles"].as_array().is_some_and(|files| files.contains(&json!("src/a.rs"))) {
            assert!(states[at + 1..].iter().any(|state| state["pendingFiles"] == json!([])),
                "every pushed pending src/a.rs is followed by an empty pendingFiles: {states:?}");
        }
    }
}

/// Polls the public queue snapshot until `check` holds, at most `LONG`; the snapshot is the observation, not the wait.
fn wait_queue(service: &BuilderService, check: impl Fn(&QueueState) -> bool) -> QueueState {
    let deadline = Instant::now() + LONG;
    loop {
        let state = service.queue_state();
        if check(&state) {
            return state;
        }
        assert!(Instant::now() < deadline, "the expected jobs did not wait on the queue: {state:?}");
        // Polling cannot subscribe to the service's private change notification.
        std::thread::sleep(Duration::from_millis(10).min(deadline.saturating_duration_since(Instant::now())));
    }
}

type KitSeam = Arc<dyn Fn() -> Result<String, String> + Send + Sync>;

/// A canned Kit release seam (never the network) answering `kit <n>` on its n-th call. The first call says it has
/// begun on the returned receiver and then waits for the returned sender (at most `LONG`), holding the job runner.
fn blocking_kit() -> (KitSeam, Receiver<()>, Sender<()>) {
    let (began, entered) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (began, released, calls) = (Mutex::new(began), Mutex::new(released), AtomicUsize::new(0));
    let seam: KitSeam = Arc::new(move || {
        let call = calls.fetch_add(1, Ordering::SeqCst) + 1;
        if call == 1 {
            let _ = began.lock().unwrap().send(());
            let _ = released.lock().unwrap().recv_timeout(LONG);
        }
        Ok(format!("kit {call}"))
    });
    (seam, entered, release)
}

/// The reply to request `id` among the service's message lines, reading more into `seen` as needed (at most `LONG`).
fn reply_to(messages: &Receiver<String>, seen: &mut Vec<Value>, id: u64) -> Value {
    let deadline = Instant::now() + LONG;
    loop {
        if let Some(found) = seen.iter().find(|m| m["id"] == id) {
            return found.clone();
        }
        let line = messages.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("a reply");
        seen.push(serde_json::from_str(&line).unwrap());
    }
}

#[test]
fn a_maintenance_window_queued_before_a_sync_lets_the_sync_finish_first_and_answers_every_step() {
    let tree = temp_tree("builder-service-maintenance");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    let index_options = ::index::IndexOptions::default();
    ::index::index_repo(&repo, &store, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();
    let root = repo.to_string_lossy().into_owned();
    let (kit, entered, release) = blocking_kit();
    let (to_wire, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut service_options = options(&tree.root.join("state"), to_wire, jobs.clone());
    service_options.kit_releases = kit;
    let service = BuilderService::start(service_options).unwrap();
    let mut seen = Vec::new();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: root.clone(), anchor_root: None });
    assert_eq!(reply_to(&messages, &mut seen, 1)["result"], json!({ "kind": "ready", "root": root }));
    service.handle(BuilderRequest::CaughtUp { id: 2, root: root.clone() });

    std::thread::scope(|scope| {
        let service = &service;
        scope.spawn(move || service.handle(BuilderRequest::RunMaintenance { id: 3 }));
        entered.recv_timeout(LONG).expect("the first window reaches its Kit release step");
        scope.spawn(move || service.handle(BuilderRequest::RunMaintenance { id: 4 }));
        let queued = wait_queue(service, |state| {
            state.waiting.iter().filter(|job| job.kind.is_maintenance())
                .map(|job| (job.kind, job.root.as_str())).collect::<Vec<_>>()
                == [
                    (JobKind::MaintainCleanUp, MAINTENANCE_ROOT),
                    (JobKind::MaintainTruncateWal, root.as_str()),
                    (JobKind::MaintainRemoveGone, MAINTENANCE_ROOT),
                    (JobKind::MaintainPins, MAINTENANCE_ROOT),
                    (JobKind::MaintainKitRelease, MAINTENANCE_ROOT),
                ]
        });
        let window_ids: Vec<String> = queued.waiting.iter().filter(|job| job.kind.is_maintenance())
            .map(|job| job.id.clone()).collect();
        let sync_root = root.clone();
        scope.spawn(move || service.handle(BuilderRequest::Sync { id: 5, root: sync_root }));
        wait_queue(service, |state| {
            window_ids.iter().all(|id| state.waiting.iter().any(|job| &job.id == id))
                && state.waiting.iter().any(|job| job.kind == JobKind::Sync && job.root == root)
        });
        release.send(()).unwrap();
    });

    assert_eq!(reply_to(&messages, &mut seen, 3)["ok"], true);
    assert_eq!(reply_to(&messages, &mut seen, 5)["result"], json!({ "filesChanged": 0 }));
    let answered = reply_to(&messages, &mut seen, 4);
    assert_eq!(answered["ok"], true, "{answered}");
    let report: MaintenanceReport = serde_json::from_value(answered["result"].clone()).unwrap();
    let steps: Vec<(&str, Option<&str>)> =
        report.steps.iter().map(|step| (step.step.as_str(), step.root.as_deref())).collect();
    assert_eq!(
        steps,
        [
            ("maintain-clean-up", None),
            ("maintain-truncate-wal", Some(root.as_str())),
            ("maintain-remove-gone", None),
            ("maintain-pins", None),
            ("maintain-kit-release", None),
        ]
    );
    assert_eq!(report.steps[4].outcome, StepOutcome::Done("kit 2".into()));

    let tails: Vec<String> = jobs.all().iter().map(|line| line.split_once(' ').unwrap().1.to_string()).collect();
    let released = tails.iter().position(|tail| tail.starts_with("job end maintain-kit-release ")).unwrap();
    let starts: Vec<&String> = tails[released + 1..].iter().filter(|tail| tail.starts_with("job start ")).collect();
    assert_eq!(starts.first().map(|tail| tail.as_str()), Some(format!("job start sync {root}").as_str()), "{tails:?}");
    assert_eq!(starts.len(), 6, "then the second window's five jobs: {tails:?}");
    service.stop(LONG);
}
