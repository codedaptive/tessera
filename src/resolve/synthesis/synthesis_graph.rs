//! The graph reads used by synthesis (fork 4fdda779, callback-synthesizer.ts's QueryBuilder reads).

use std::collections::BTreeSet;

use crate::shared::{Edge, EdgeKind, Language, Node, NodeKind};

/// Read-only graph surface for the fork's synthesis passes (4fdda779).
pub trait SynthesisGraph {
    /// Nodes ordered by file path, start line and id (4fdda779, getNodesByKind).
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node>;
    /// Outgoing edges ordered by kind, target, line and column; no kinds means all (4fdda779).
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge>;
    /// Incoming edges ordered by kind, source, line and column; no kinds means all (4fdda779).
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge>;
    /// The node with this id, if present (4fdda779, getNodeById).
    fn node_by_id(&self, id: &str) -> Option<Node>;
    /// Exact-name matches ordered by file path, start line and id (4fdda779, getNodesByName).
    fn nodes_by_name(&self, name: &str) -> Vec<Node>;
    /// Distinct languages of file records, including files without nodes (4fdda779).
    fn file_languages(&self) -> BTreeSet<Language>;
}
