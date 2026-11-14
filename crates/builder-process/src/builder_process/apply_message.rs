//! `apply_message`: one message from the builder, into the client's state.

use super::client_key::client_key;
use super::client_state::ClientState;
use ::builder::BuilderPush;
use ::builder::BuilderReply;
use ::builder::BuilderToServer;
use ::watch_sync::WatchSyncError;

/// The fork's `onMessage`. A reply answers its waiting request (`ok` with its result; otherwise `LockUnavailable`
/// for the error name `LockUnavailableError`, `NotHeld` for `NotHeldError`, else `Failed`, the message kept); a reply
/// nobody waits for is dropped.
/// `ready` marks the builder up and returns true: the caller sends the held roots and builds again. `freshness` is
/// kept whether or not the root is held yet (the first push arrives before the `ensure` reply that makes it held).
/// `released` forgets the root.
pub(super) fn apply_message(state: &mut ClientState, message: BuilderToServer) -> bool {
    match message {
        BuilderToServer::Reply(reply) => {
            if let Some(slot @ None) = state.pending.get_mut(&reply.id) {
                *slot = Some(result_of(reply));
            }
            false
        }
        BuilderToServer::Push(BuilderPush::Ready { .. }) => {
            state.up = true;
            true
        }
        BuilderToServer::Push(BuilderPush::Freshness { state: freshness }) => {
            state.fresh.insert(client_key(&freshness.root), freshness);
            false
        }
        BuilderToServer::Push(BuilderPush::Released { root }) => {
            let key = client_key(&root);
            state.held.remove(&key);
            state.fresh.remove(&key);
            false
        }
    }
}

fn result_of(reply: BuilderReply) -> Result<Option<serde_json::Value>, WatchSyncError> {
    if reply.ok {
        return Ok(reply.result);
    }
    let message = reply.error.unwrap_or_default();
    match reply.error_name.as_deref() {
        Some("LockUnavailableError") => Err(WatchSyncError::LockUnavailable(message)),
        Some("NotHeldError") => Err(WatchSyncError::NotHeld(message)),
        _ => Err(WatchSyncError::Failed(message)),
    }
}
