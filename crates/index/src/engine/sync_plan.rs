//! `SyncPlan`: the reconcile's verdicts, gathered.

use ::source_files::SourceStat;

/// The paths a reconcile found, each list in candidate order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct SyncPlan {
    /// Not indexed before: extract.
    pub(super) added: Vec<String>,
    /// Indexed with other content: extract again.
    pub(super) modified: Vec<String>,
    /// Indexed and gone: delete.
    pub(super) removed: Vec<String>,
    /// Indexed with matching stat or content, including paths needing only a stat refresh.
    pub(super) unchanged: usize,
    /// Matching content hash under another stat: refresh only size and mtime, keeping the extraction rows.
    pub(super) restat: Vec<(String, SourceStat)>,
    /// Present but unreadable, with the read error.
    pub(super) unreadable: Vec<(String, String)>,
}
