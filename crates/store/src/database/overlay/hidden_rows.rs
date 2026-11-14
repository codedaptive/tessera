//! `HiddenRows`: the base rows an overlay hides and the overlay edges the base already holds, for the counts.

use ::shared::{Edge, FileRecord};

/// What a merged count subtracts from the base's and overlay's counts. Every row is read from the base through
/// `IndexRead`, so it is a row the base's own answer shows. Made by `LayeredStore::hidden_rows`.
pub(in crate::database) struct HiddenRows {
    /// Base edges with a hidden endpoint or an overridden key, once each.
    pub(in crate::database) edges: Vec<Edge>,
    /// Base files at shadowed paths.
    pub(in crate::database) files: Vec<FileRecord>,
    /// Pending base references from hidden nodes or with an overridden key.
    pub(in crate::database) pending_references: usize,
    /// Overlay edges whose key a visible base edge holds: the stack answers those once, as the base's.
    pub(in crate::database) duplicate_edges: Vec<Edge>,
}
