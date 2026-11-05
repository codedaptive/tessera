//! `SyncCandidate`: one path a sync looks at.

use crate::extract::SourceStat;

/// A path to reconcile, with what the store and discovery say of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SyncCandidate {
    /// Root-relative, `/`-separated.
    pub(super) path: String,
    /// The content hash the store records for it; `None` when it is not indexed.
    pub(super) tracked_hash: Option<String>,
    /// The stored size and whole-ms mtime; `None` for a full-content status scan or an unindexed path.
    pub(super) tracked_stat: Option<SourceStat>,
    /// Whether discovery would index it (in the scan, or passing the same gates for a named path).
    pub(super) in_scope: bool,
}
