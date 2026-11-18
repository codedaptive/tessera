//! `ChunkOut`: what resolving one chunk of a batch gives.

use ::resolve_base::types::{ResolutionStats, ResolvedRef, UnresolvedRef};
use ::shared::Edge;

/// One chunk's resolve: `resolve_all`'s resolved and unresolved references and its stats, the edges `create_edges`
/// makes from the resolved ones, and the `references` edges `unresolved_type_member_edges` makes from the
/// unresolved ones.
///
/// The two edge lists stay apart because `persist_resolved` writes every resolved edge before any type-member edge,
/// and where two edges are equal the store keeps the first; merged chunks must keep that order across the batch.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct ChunkOut {
    pub resolved: Vec<ResolvedRef>,
    pub unresolved: Vec<UnresolvedRef>,
    pub edges: Vec<Edge>,
    pub type_member_edges: Vec<Edge>,
    pub stats: ResolutionStats,
}
