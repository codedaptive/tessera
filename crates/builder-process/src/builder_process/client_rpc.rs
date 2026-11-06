//! `client_rpc`: one request to the builder and its answer.

use std::io::Write;
use std::time::{Duration, Instant};

use super::client_shared::ClientShared;
use super::when_up::when_up;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

/// How long a wait with no deadline sleeps between rechecks: every answer is announced, so this only bounds a missed
/// wake-up.
const NO_DEADLINE_RECHECK: Duration = Duration::from_secs(1);

/// The fork's `rpc`: waits for the builder to be up (at most `up_wait`), writes the request `make` builds with the
/// next id as one JSON line on the builder's stdin, and waits for its answer: the reply's result, or the reply's
/// failure, "the index builder exited" when it exits first, "the index builder was stopped", or after `timeout` (when
/// given) a failure saying so. "the index builder is not running" when it did not come up in time.
pub(super) fn client_rpc(
    shared: &ClientShared,
    make: impl FnOnce(u64) -> BuilderRequest,
    timeout: Option<Duration>,
) -> Result<Option<serde_json::Value>, WatchSyncError> {
    let not_running = || WatchSyncError::Failed("the index builder is not running".into());
    let (mut state, up) = when_up(shared, shared.lock(), shared.options.timings.up_wait);
    let stdin = match state.child.as_ref().and_then(|child| child.stdin.clone()) {
        Some(stdin) if up => stdin,
        _ => return Err(not_running()),
    };
    let id = state.next_id;
    state.next_id += 1;
    state.pending.insert(id, None);
    drop(state);

    let mut line = serde_json::to_string(&make(id)).unwrap_or_default();
    line.push('\n');
    let written = {
        let mut stdin = stdin.lock().unwrap_or_else(|e| e.into_inner());
        stdin.write_all(line.as_bytes()).and_then(|()| stdin.flush())
    };
    drop(stdin);
    let mut state = shared.lock();
    if let Err(e) = written {
        state.pending.remove(&id);
        return Err(WatchSyncError::Failed(format!("cannot write to the index builder: {e}")));
    }
    let deadline = timeout.map(|timeout| (Instant::now() + timeout, timeout));
    loop {
        match state.pending.get(&id) {
            Some(Some(_)) => return state.pending.remove(&id).flatten().unwrap_or_else(|| Err(not_running())),
            Some(None) => {}
            None => return Err(not_running()),
        }
        let wait = match deadline {
            Some((at, timeout)) => {
                let now = Instant::now();
                if now >= at {
                    state.pending.remove(&id);
                    let ms = timeout.as_millis();
                    return Err(WatchSyncError::Failed(format!("the index builder did not answer within {ms} ms")));
                }
                at - now
            }
            None => NO_DEADLINE_RECHECK,
        };
        state = shared.wait(state, wait);
    }
}
