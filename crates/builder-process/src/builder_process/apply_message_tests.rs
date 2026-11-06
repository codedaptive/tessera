use std::time::Duration;

use serde_json::json;

use super::apply_message::apply_message;
use super::client_state::ClientState;
use ::builder::BuilderFreshness;
use ::builder::BuilderPush;
use ::builder::BuilderReply;
use ::builder::BuilderToServer;
use ::watch_sync::WatchSyncError;

fn state() -> ClientState {
    ClientState::new(Duration::from_millis(200))
}

fn reply(id: u64, ok: bool, error_name: Option<&str>) -> BuilderToServer {
    BuilderToServer::Reply(BuilderReply {
        id,
        ok,
        result: ok.then(|| json!({ "filesChanged": 2 })),
        error: (!ok).then(|| "held elsewhere".to_string()),
        error_name: error_name.map(str::to_string),
    })
}

#[test]
fn a_reply_answers_its_waiting_request_and_nothing_else() {
    let mut state = state();
    state.pending.insert(1, None);
    state.pending.insert(2, None);
    state.pending.insert(3, None);
    assert!(!apply_message(&mut state, reply(1, true, None)));
    apply_message(&mut state, reply(2, false, Some("LockUnavailableError")));
    apply_message(&mut state, reply(3, false, Some("Error")));
    apply_message(&mut state, reply(9, true, None));
    assert_eq!(state.pending[&1], Some(Ok(Some(json!({ "filesChanged": 2 })))));
    assert_eq!(state.pending[&2], Some(Err(WatchSyncError::LockUnavailable("held elsewhere".into()))));
    assert_eq!(state.pending[&3], Some(Err(WatchSyncError::Failed("held elsewhere".into()))));
    assert!(!state.pending.contains_key(&9));
}

#[test]
fn ready_marks_the_builder_up_and_asks_for_the_resend() {
    let mut state = state();
    assert!(apply_message(&mut state, BuilderToServer::Push(BuilderPush::Ready { pid: 4 })));
    assert!(state.up);
}

#[test]
fn freshness_is_kept_before_the_root_is_held_and_released_forgets_the_root() {
    let mut state = state();
    let fresh = BuilderFreshness {
        root: "/x/r".into(),
        watching: true,
        degraded_reason: None,
        recovering: false,
        pending_files: vec!["a.rs".into()],
    };
    apply_message(&mut state, BuilderToServer::Push(BuilderPush::Freshness { state: fresh.clone() }));
    assert_eq!(state.fresh.get("/x/r"), Some(&fresh));
    state.held.insert("/x/r".into(), "/x/r".into());
    apply_message(&mut state, BuilderToServer::Push(BuilderPush::Released { root: "/x/r".into() }));
    assert!(state.held.is_empty() && state.fresh.is_empty());
}
