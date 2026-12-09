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
/// kept under its root and the push's folder whether or not that hold is held yet (the first push arrives before the
/// `ensure` reply that makes it held). `released` forgets its root in the push's folder only; the root's holds in
/// other folders stay. `progress` is buffered after the earlier progress of its request when that request's caller
/// takes progress (it has an entry in `progress`), and dropped otherwise.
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
        BuilderToServer::Push(BuilderPush::Freshness { state: freshness, folder }) => {
            state.fresh.insert(client_key(&freshness.root, folder.as_deref()), freshness);
            false
        }
        BuilderToServer::Push(BuilderPush::Released { root, folder }) => {
            let key = client_key(&root, folder.as_deref());
            state.held.remove(&key);
            state.fresh.remove(&key);
            false
        }
        BuilderToServer::Push(BuilderPush::Progress { request, progress }) => {
            if let Some(buffered) = state.progress.get_mut(&request) {
                buffered.push(progress.into());
            }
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
