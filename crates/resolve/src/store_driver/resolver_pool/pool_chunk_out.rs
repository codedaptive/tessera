//! `PoolChunkOut`: what one chunk of a batch gives. A local stand-in for P1's `ChunkOut`
//! (`store_driver/parallel_chunks/chunk_out.rs`, not in this tree), with the same fields in the same order and of the
//! same types, reached only through the `ChunkOut` alias in `mod.rs`; P3 swaps that alias for P1's type.

use ::resolve_base::types::{ResolutionStats, ResolvedRef, UnresolvedRef};
use ::shared::Edge;

/// One chunk's resolution and the edges it gives. The two edge lists are kept apart because the writer stores every
/// resolved edge before the type-member ones (`persist_batch`), so a merge of chunks must keep that split.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PoolChunkOut {
    /// The chunk's resolved references, in input order.
    pub resolved: Vec<ResolvedRef>,
    /// The chunk's unresolved references, in input order.
    pub unresolved: Vec<UnresolvedRef>,
    /// `create_edges` over `resolved`.
    pub edges: Vec<Edge>,
    /// `unresolved_type_member_edges` over `unresolved`.
    pub type_member_edges: Vec<Edge>,
    /// The chunk's counts: total, resolved, unresolved, and resolved per method.
    pub stats: ResolutionStats,
}
