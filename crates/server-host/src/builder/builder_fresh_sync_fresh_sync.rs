//! `BuilderFreshSync` as a tool's `FreshSync`: `hold`, `sync_now`, `sync_within`, `sync_racing` and `sync_paths`.

use super::{BuilderFreshSync, ProjectBuilder};
use ::builder::PathsSync;
use ::server_core::protocol::{FreshSync, FreshSyncError, FreshSyncRace};
use ::watch_sync::WatchSyncError;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;

impl FreshSync for BuilderFreshSync {
    /// `ProjectBuilder::ensure` of `root` anchored at `root`. Its outcome is not read: the sync that follows
    /// answers for the root, a writer lock another process holds included.
    fn hold(&self, root: &Path) {
        self.builder.ensure(root, root);
    }

    /// `ProjectBuilder::sync` on the same root, its answer translated as `translated_sync` says.
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        translated_sync(self.builder.as_ref(), root)
    }

    /// `sync_racing`'s answer; a sync still running at `within` is `Failed` and left running: the builder runs
    /// the job to its end, and nothing waits for it (fork 4fdda779 src/extensions/host/fresh/checkpoint.ts:312-319).
    fn sync_within(&self, root: &Path, within: Duration) -> Result<usize, FreshSyncError> {
        match self.sync_racing(root, within) {
            FreshSyncRace::Done(answer) => answer,
            FreshSyncRace::StillRunning(_) => Err(FreshSyncError::Failed(format!(
                "the index builder did not answer within {} ms",
                within.as_millis()
            ))),
        }
    }

    /// `sync_now`'s sync on its own thread, raced against `within`, as the fork races its sync against the time
    /// left (checkpoint.ts:355-366): its answer in time is `Done`; past `within` the sync keeps running and its
    /// receiver is `StillRunning`. A sync thread that ends without an answer (the builder panicked) is
    /// `Done(Failed("sync failed"))`, the fork's text for a failure with no message (checkpoint.ts:369).
    fn sync_racing(&self, root: &Path, within: Duration) -> FreshSyncRace {
        let (answer, answered) = mpsc::channel();
        let builder = Arc::clone(&self.builder);
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            // A receiver dropped after the race makes the send fail; the sync itself has still run.
            let _ = answer.send(translated_sync(builder.as_ref(), &root));
        });
        match answered.recv_timeout(within) {
            Ok(result) => FreshSyncRace::Done(result),
            Err(RecvTimeoutError::Timeout) => FreshSyncRace::StillRunning(answered),
            Err(RecvTimeoutError::Disconnected) => FreshSyncRace::Done(Err(FreshSyncError::Failed("sync failed".into()))),
        }
    }

    /// `ProjectBuilder::sync_paths` on the same root and paths: a builder that cannot help is `NoBuilder`, its
    /// answer passes through unchanged, and its errors are translated as `fresh_sync_error` says.
    fn sync_paths(&self, root: &Path, paths: &[String]) -> Result<PathsSync, FreshSyncError> {
        self.builder.sync_paths(root, paths).ok_or(FreshSyncError::NoBuilder)?.map_err(fresh_sync_error)
    }
}

/// `ProjectBuilder::sync` on `root`, its answer translated: a builder that cannot help is `NoBuilder`, a sync error
/// is translated as `fresh_sync_error` says, and a sync result is the count of files it added, modified or removed,
/// as the builder counts its `filesChanged`. A root another writer process owns (`Ok(None)`) is `Ok(0)`: that
/// process syncs it, so `0` does not mean fresh.
fn translated_sync(builder: &dyn ProjectBuilder, root: &Path) -> Result<usize, FreshSyncError> {
    let synced = builder.sync(root).ok_or(FreshSyncError::NoBuilder)?.map_err(fresh_sync_error)?;
    Ok(synced.map_or(0, |sync| sync.added.len() + sync.modified.len() + sync.removed.len()))
}

/// A builder sync error as a tool sees it: a held writer lock is `LockContended`, every other error is `Failed`;
/// messages are kept. The last arm catches every other variant, so this match keeps compiling when watch-sync adds
/// one.
fn fresh_sync_error(e: WatchSyncError) -> FreshSyncError {
    match e {
        WatchSyncError::LockUnavailable(m) => FreshSyncError::LockContended(m),
        e => FreshSyncError::Failed(e.message().to_string()),
    }
}
