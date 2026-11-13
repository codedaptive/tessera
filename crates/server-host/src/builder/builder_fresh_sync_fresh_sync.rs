//! `BuilderFreshSync` as a tool's `FreshSync`.

use super::BuilderFreshSync;
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::watch_sync::WatchSyncError;
use std::path::Path;

impl FreshSync for BuilderFreshSync<'_> {
    /// `ProjectBuilder::sync` on the same root, its answer translated: a builder that cannot help is
    /// `NoBuilder`, a held writer lock is `LockContended`, any other failure is `Failed`; messages are kept. The
    /// count passes through, so `Ok(0)` may mean a root another writer process holds, not synced here.
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        match self.builder.sync(root) {
            None => Err(FreshSyncError::NoBuilder),
            Some(Ok(changed)) => Ok(changed),
            Some(Err(WatchSyncError::LockUnavailable(m))) => Err(FreshSyncError::LockContended(m)),
            Some(Err(WatchSyncError::Failed(m))) => Err(FreshSyncError::Failed(m)),
        }
    }
}
