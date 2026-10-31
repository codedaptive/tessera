//! `ResolvedRef`: a reference linked to its target node.

use super::{AlsoTarget, ResolvedBy, UnresolvedRef};
use crate::shared::EdgeKind;

/// A resolved reference (the fork's `ResolvedRef`).
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedRef {
    /// The reference this resolves.
    pub original: UnresolvedRef,
    /// Id of the target node.
    pub target_node_id: String,
    /// Confidence, 0 to 1.
    pub confidence: f64,
    /// The strategy that resolved it.
    pub resolved_by: ResolvedBy,
    /// The edge kind when it is not the reference's own (the original kind goes to `metadata.refKind`).
    pub edge_kind: Option<EdgeKind>,
    /// Extra metadata the strategy wants on the edge.
    pub metadata: Option<serde_json::Map<String, serde_json::Value>>,
    /// Picked by a name-only strategy (the receiver's word, not its type). Not persisted.
    pub by_name: bool,
    /// The other targets of a reference that names several.
    pub also_targets: Vec<AlsoTarget>,
}
