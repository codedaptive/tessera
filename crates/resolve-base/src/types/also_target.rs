//! `AlsoTarget`: one more target of a reference that names several.

/// The other targets when one reference names several (a navigation whose destination is a conditional reaches every
/// arm). `create_edges` fans these out into an edge apiece.
#[derive(Debug, Clone, PartialEq)]
pub struct AlsoTarget {
    /// The target node id.
    pub target_node_id: String,
    /// This target's own edge metadata.
    pub metadata: Option<serde_json::Map<String, serde_json::Value>>,
}
