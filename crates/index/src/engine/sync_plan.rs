//! `SyncPlan`: the reconcile's verdicts, gathered.

/// The paths a reconcile found, each list in candidate order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct SyncPlan {
    /// Not indexed before: extract.
    pub(super) added: Vec<String>,
    /// Indexed with other content: extract again.
    pub(super) modified: Vec<String>,
    /// Indexed and gone: delete.
    pub(super) removed: Vec<String>,
    /// Indexed with the same content: nothing.
    pub(super) unchanged: usize,
    /// Present but unreadable, with the read error.
    pub(super) unreadable: Vec<(String, String)>,
}
