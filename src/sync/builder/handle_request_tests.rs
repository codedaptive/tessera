use super::builder_test_support::{indexed_repo, service};
use super::handle_request::{handle_request, reply};
use super::{BuilderReply, BuilderRequest, BuilderToServer};
use crate::sync::WatchSyncError;

fn last_reply(sent: &[BuilderToServer]) -> BuilderReply {
    sent.iter()
        .rev()
        .find_map(|message| match message {
            BuilderToServer::Reply(reply) => Some(reply.clone()),
            BuilderToServer::Push(_) => None,
        })
        .expect("a reply")
}

#[test]
fn each_request_gets_one_reply_with_its_id() {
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
    assert_eq!((failed.id, failed.ok, failed.error_name.as_deref()), (7, false, Some("Error")));
    assert_eq!(failed.error.as_deref(), Some("/nowhere is not held by the index builder"));
    let busy = reply(8, Err(WatchSyncError::LockUnavailable("held".into())));
    assert_eq!((busy.error.as_deref(), busy.error_name.as_deref()), (Some("held"), Some("LockUnavailableError")));
}
