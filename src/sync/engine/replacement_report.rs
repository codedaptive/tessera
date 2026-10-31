//! `ReplacementReport`: what clearing one file's old rows did.

/// The counts of `prepare_replacement` or `remove_tracked` for one file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct ReplacementReport {
    /// Old nodes deleted.
    pub(super) nodes_removed: usize,
    /// Other files' edges moved onto the nodes that replace their targets.
    pub(super) edges_reattached: usize,
    /// Other files' edges turned back into pending references.
    pub(super) references_resurrected: usize,
}
