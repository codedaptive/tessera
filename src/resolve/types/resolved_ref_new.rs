//! `ResolvedRef::new`: the common case, one target and no extras.

use super::{ResolvedBy, ResolvedRef, UnresolvedRef};

impl ResolvedRef {
    /// A resolution of `original` to `target_node_id`: no edge-kind override, metadata or extra targets.
    pub fn new(
        original: &UnresolvedRef,
        target_node_id: &str,
        confidence: f64,
        by: ResolvedBy,
    ) -> ResolvedRef {
        ResolvedRef {
            original: original.clone(),
            target_node_id: target_node_id.to_string(),
            confidence,
            resolved_by: by,
            edge_kind: None,
            metadata: None,
            by_name: false,
            also_targets: Vec::new(),
        }
    }
}
