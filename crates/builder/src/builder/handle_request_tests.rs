use std::path::Path;
use std::sync::Arc;

use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
use queuekit::{PersistenceKitBackend, QueueBackend};

use super::builder_test_support::{idle_shared, indexed_repo, service, service_with};
use super::handle_request::{handle_request, reply};
use super::{BuilderReply, BuilderRequest, BuilderToServer, MaintenanceReport, StepOutcome};
use crate::JobKind;
use ::watch_sync::WatchSyncError;
use crate::BUILDER_QUEUE_FILENAME;

fn last_reply(sent: &[BuilderToServer]) -> BuilderReply {
    sent.iter()
        .rev()
        .find_map(|message| match message {
            BuilderToServer::Reply(reply) => Some(reply.clone()),
            BuilderToServer::Push(_) => None,
        })
        .expect("a reply")
}

/// The ids of the done rows in the queue file of `state_dir`, read on a connection of the test's own.
fn done_ids(state_dir: &Path) -> Vec<String> {
    let path = state_dir.join(BUILDER_QUEUE_FILENAME).to_string_lossy().into_owned();
    let backend = BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 };
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend)).unwrap());
    PersistenceKitBackend::new(storage).completed(None).unwrap().into_iter().map(|job| job.id.0).collect()
}

#[test]
fn clean_up_queue_runs_the_seam_answers_removed_zero_and_keeps_done_rows() {
    let (shared, recorded) = idle_shared("handle-request-clean-up");
    let done = {
        let mut state = shared.lock();
        let id = state.queue.enqueue(JobKind::Sync, "/a", &[]).unwrap();
        state.queue.lease().unwrap();
        state.queue.complete(&id).unwrap();
        id
    };
    assert_eq!(done_ids(&recorded.options.state_dir), [done.clone()]);

    handle_request(&shared, BuilderRequest::CleanUpQueue { id: 5 });

    assert_eq!(recorded.sent.all(), [BuilderToServer::Reply(reply(5, Ok(Some(serde_json::json!({ "removed": 0 })))))]);
    assert_eq!(shared.lock().queue.clean_ups, 1, "the queue's clean-up seam ran once");
    assert_eq!(done_ids(&recorded.options.state_dir), [done], "the done row stays");
}

fn failed(id: u64, message: &str) -> BuilderToServer {
    BuilderToServer::Reply(reply(id, Err(WatchSyncError::Failed(message.into()))))
}

// Fork service.ts:121-126; fences.ts:45-50, 128-145: fence, drain and unfence answer at once, a relative root
// is refused before the kind, and a second fence of the root is refused.
#[test]
fn rit_fence_drain_and_unfence_answer_on_the_request_thread() {
    let root = super::builder_test_support::repo("handle-request-fence-repo");
    let name = root.to_string_lossy().into_owned();
    let (shared, recorded) = idle_shared("handle-request-fence");
    let fence = |id, root: &str, kind| BuilderRequest::Fence { id, root: root.into(), kind };
    handle_request(&shared, fence(1, "relative", Some(serde_json::json!("bogus"))));
    handle_request(&shared, fence(2, &name, Some(serde_json::Value::Null)));
    handle_request(&shared, fence(3, &name, None));
    handle_request(&shared, fence(4, &name, Some(serde_json::json!("release"))));
    handle_request(&shared, BuilderRequest::Drain { id: 5, root: name.clone() });
    handle_request(&shared, BuilderRequest::Unfence { id: 6, root: name.clone() });
    handle_request(&shared, BuilderRequest::Unfence { id: 7, root: "relative".into() });
    assert_eq!(
        recorded.sent.all(),
        [
            failed(1, "the root must be an absolute path: relative"),
            failed(2, "unknown fence kind: null"),
            BuilderToServer::Reply(reply(3, Ok(None))),
            failed(4, "Another index rebuild is already in progress."),
            BuilderToServer::Reply(reply(5, Ok(None))),
            BuilderToServer::Reply(reply(6, Ok(None))),
            failed(7, "the root must be an absolute path: relative"),
        ]
    );
    assert!(!shared.lock().fences.is_fenced(&root));
}

// S-139 assigns not-held its own wire error name, preserving the message.
#[test]
fn s139_not_held_reply_names_and_preserves_error() {
    let answer = reply(7, Err(WatchSyncError::NotHeld("/nowhere is not held by the index builder".into())));
    assert_eq!((answer.id, answer.ok, answer.result), (7, false, None));
    assert_eq!(answer.error.as_deref(), Some("/nowhere is not held by the index builder"));
    assert_eq!(answer.error_name.as_deref(), Some("NotHeldError"));
}

// S-139 leaves ordinary failures named Error.
#[test]
fn s139_failed_reply_keeps_error_name() {
    let answer = reply(8, Err(WatchSyncError::Failed("sync failed".into())));
    assert_eq!((answer.id, answer.ok, answer.result), (8, false, None));
    assert_eq!((answer.error.as_deref(), answer.error_name.as_deref()), (Some("sync failed"), Some("Error")));
}

// S-139 leaves lock contention named LockUnavailableError.
#[test]
fn s139_lock_unavailable_reply_keeps_error_name() {
    let answer = reply(9, Err(WatchSyncError::LockUnavailable("held".into())));
    assert_eq!((answer.id, answer.ok, answer.result), (9, false, None));
    assert_eq!((answer.error.as_deref(), answer.error_name.as_deref()), (Some("held"), Some("LockUnavailableError")));
}

mod integration {
    use super::*;

    #[test]
    fn rit_each_request_gets_one_reply_with_its_id() {
        let root = indexed_repo("handle-request-repo");
        let (service, recorded) = service("handle-request");
        let key = root.to_string_lossy().into_owned();
        handle_request(&service.shared, BuilderRequest::Ensure { id: 1, project_path: key.clone(), anchor_root: None });
        let ensured = last_reply(&recorded.sent.all());
        assert_eq!((ensured.id, ensured.ok), (1, true));
        assert_eq!(ensured.result, Some(serde_json::json!({ "kind": "ready", "root": key })));
        handle_request(&service.shared, BuilderRequest::CaughtUp { id: 2, root: key.clone() });
        assert_eq!(last_reply(&recorded.sent.all()), reply(2, Ok(None)));
        handle_request(&service.shared, BuilderRequest::Sync { id: 3, root: key.clone() });
        assert_eq!(last_reply(&recorded.sent.all()).result, Some(serde_json::json!({ "filesChanged": 0 })));
        handle_request(&service.shared, BuilderRequest::Release { id: 4, root: key });
        assert_eq!(last_reply(&recorded.sent.all()), reply(4, Ok(None)));
    }

    #[test]
    fn a_failure_names_its_error_as_the_forks_client_reads_it() {
        let (service, recorded) = service("handle-request-failed");
        handle_request(&service.shared, BuilderRequest::Sync { id: 7, root: "/nowhere".into() });
        let failed = last_reply(&recorded.sent.all());
        // S-139 distinguishes a sync of an unheld root on the wire.
        assert_eq!((failed.id, failed.ok, failed.error_name.as_deref()), (7, false, Some("NotHeldError")));
        assert_eq!(failed.error.as_deref(), Some("/nowhere is not held by the index builder"));
        let busy = reply(8, Err(WatchSyncError::LockUnavailable("held".into())));
        assert_eq!((busy.error.as_deref(), busy.error_name.as_deref()), (Some("held"), Some("LockUnavailableError")));
    }

    #[test]
    fn run_maintenance_replies_ok_with_the_windows_report_as_json() {
        let (service, recorded) = service_with("handle-request-maintenance", |options| {
            options.kit_releases = Arc::new(|| Ok("kit fine".into()));
        });
        handle_request(&service.shared, BuilderRequest::RunMaintenance { id: 6 });
        let answered = last_reply(&recorded.sent.all());
        assert_eq!((answered.id, answered.ok, answered.error.as_deref()), (6, true, None));
        let report: MaintenanceReport = serde_json::from_value(answered.result.expect("a report")).unwrap();
        let names: Vec<&str> = report.steps.iter().map(|step| step.step.as_str()).collect();
        assert_eq!(
            names,
            ["maintain-clean-up", "maintain-truncate-wal", "maintain-remove-gone", "maintain-pins", "maintain-kit-release"]
        );
        assert_eq!(report.steps[4].outcome, StepOutcome::Done("kit fine".into()));
    }

    // A discard of the root's abandoned index holds its `rebuild.pid` under this pid: the fence lands after it.
    #[test]
    fn zit_a_fence_waits_while_the_roots_abandoned_index_is_discarded() {
        let root = super::super::builder_test_support::repo("handle-request-fence-discard-repo");
        let name = root.to_string_lossy().into_owned();
        let (shared, recorded) = idle_shared("handle-request-fence-discard");
        let key = super::super::root_key::root_key(&root);
        shared.lock().discarding.insert(key.clone());
        let fencing = {
            let shared = Arc::clone(&shared);
            let request = BuilderRequest::Fence { id: 1, root: name, kind: None };
            std::thread::spawn(move || handle_request(&shared, request))
        };
        let answered = recorded.sent.wait_for_within(std::time::Duration::from_millis(300), |sent| !sent.is_empty());
        assert!(!answered, "no reply while the discard runs");
        assert!(!shared.lock().fences.is_fenced(&root), "no fence while the discard runs");
        shared.lock().discarding.remove(&key);
        shared.notify();
        fencing.join().unwrap();
        assert_eq!(recorded.sent.all(), [BuilderToServer::Reply(reply(1, Ok(None)))]);
        let mut state = shared.lock();
        assert!(state.fences.is_fenced(&root), "fenced once the discard ended");
        state.fences.release_all();
    }
}
