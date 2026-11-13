//! `FreshSync`: a handle a tool uses to have a root synced before it answers.

use super::FreshSyncError;
use std::path::Path;

/// A way to bring one root's index up to date on demand, lent to a tool for one call through `SessionCall`.
pub trait FreshSync: Send + Sync {
    /// Sync `root` now and return when done, with the count of files the sync added, changed or removed.
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError>;
}
