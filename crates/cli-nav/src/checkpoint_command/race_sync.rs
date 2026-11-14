//! `race_sync`: run one sync against the time left in the `--fresh` bound (fork 4fdda779 checkpoint.ts:355-365).

use super::{fresh_sync_failure::FreshSyncFailure, sync_race::SyncRace};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// Runs `sync` on a new thread and waits up to `remaining` for its outcome. A thread that ends without sending
/// one (it panicked) is `Failed("sync failed")`, the fork's text for a failure with no message.
pub(crate) fn race_sync(
    sync: impl FnOnce() -> Result<(), FreshSyncFailure> + Send + 'static,
    remaining: Duration,
) -> SyncRace {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        // The receiver is gone only when nobody waits for the outcome any more.
        let _ = sender.send(sync());
    });
    match receiver.recv_timeout(remaining) {
        Ok(outcome) => SyncRace::Done(outcome),
        Err(RecvTimeoutError::Timeout) => SyncRace::StillRunning(receiver),
        Err(RecvTimeoutError::Disconnected) => {
            SyncRace::Done(Err(FreshSyncFailure::Failed("sync failed".to_string())))
        }
    }
}
