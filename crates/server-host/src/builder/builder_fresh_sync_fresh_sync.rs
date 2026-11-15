//! `BuilderFreshSync` as a tool's `FreshSync`.

use super::{BuilderFreshSync, ProjectBuilder};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::watch_sync::WatchSyncError;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;

impl FreshSync for BuilderFreshSync {
    /// `ProjectBuilder::sync` on the same root, its answer translated as `translated_sync` says.
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        translated_sync(self.builder.as_ref(), root)
    }

    /// `sync_now`'s sync on its own thread, raced against `within`, as the fork races its sync against the
    /// time left (fork 4fdda779 src/extensions/host/fresh/checkpoint.ts:355-366). A sync that has not answered
    /// by then is `Failed` and left running: the builder runs the job to its end, and the server does not wait
    /// for it (checkpoint.ts:312-319). A sync thread that ends without an answer (the builder panicked) is
    /// `Failed("sync failed")`, the fork's text for a failure with no message (checkpoint.ts:369).
    fn sync_within(&self, root: &Path, within: Duration) -> Result<usize, FreshSyncError> {
        let (answer, answered) = mpsc::channel();
        let builder = Arc::clone(&self.builder);
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            // After a timeout the receiver is gone and the send fails; the sync itself has still run.
            let _ = answer.send(translated_sync(builder.as_ref(), &root));
        });
        match answered.recv_timeout(within) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => Err(FreshSyncError::Failed(format!(
                "the index builder did not answer within {} ms",
                within.as_millis()
            ))),
            Err(RecvTimeoutError::Disconnected) => Err(FreshSyncError::Failed("sync failed".into())),
        }
    }
}

/// `ProjectBuilder::sync` on `root`, its answer translated: a builder that cannot help is `NoBuilder`, a held
/// writer lock is `LockContended`, every other sync error is `Failed`; messages are kept. The last arm catches
/// every other variant, so this match keeps compiling when watch-sync adds one. The count passes through, so
/// `Ok(0)` may mean a root another writer process holds, not synced here.
fn translated_sync(builder: &dyn ProjectBuilder, root: &Path) -> Result<usize, FreshSyncError> {
    match builder.sync(root) {
        None => Err(FreshSyncError::NoBuilder),
        Some(Ok(changed)) => Ok(changed),
        Some(Err(WatchSyncError::LockUnavailable(m))) => Err(FreshSyncError::LockContended(m)),
        Some(Err(e)) => Err(FreshSyncError::Failed(e.message().to_string())),
    }
}
