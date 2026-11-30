//! `FreshSync`: a handle a tool uses to have a root synced before it answers.

use super::FreshSyncError;
use std::path::Path;
use std::time::Duration;

/// A way to bring one root's index up to date on demand, lent to a tool for one call through `SessionCall`: the
/// whole root (`sync_now`, `sync_within`) or named paths of it (`sync_paths`).
pub trait FreshSync: Send + Sync {
    /// Sync `root` now and return when done, with the count of files the sync added, changed or removed. `0` is
    /// not proof the root is fresh: it also comes back, with nothing synced here, when another writer process
    /// holds the root (that process syncs it).
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError>;

    /// Sync `root`, returning by `within` when the handle can race its sync against that bound; the answer is
    /// `sync_now`'s. The default, for a handle that cannot race its sync, is `sync_now`, which waits for it.
    fn sync_within(&self, root: &Path, _within: Duration) -> Result<usize, FreshSyncError> {
        self.sync_now(root)
    }

    /// Sync the named root-relative `paths` of `root` now and return the builder's answer: the accepted paths,
    /// the refused ones each with its reason, and how many files the sync added, changed or removed. The accepted
    /// and refused lists are the shape `changed` answers in (server spec rule 38). The default, for a handle with no
    /// builder, is `NoBuilder`.
    fn sync_paths(&self, _root: &Path, _paths: &[String]) -> Result<::builder::PathsSync, FreshSyncError> {
        Err(FreshSyncError::NoBuilder)
    }
}
