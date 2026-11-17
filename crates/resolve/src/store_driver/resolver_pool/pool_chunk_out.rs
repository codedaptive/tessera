//! `PoolChunkOut`: what one chunk of a batch gives. A local stand-in for P1's `ChunkOut`
//! (resolve-parallel-p1-chunks), reached only through the `ChunkOut` alias in `mod.rs`; P3 replaces it with P1's.

use ::resolve_base::types::ResolutionResult;
use ::shared::Edge;

/// One chunk's resolution and the edges it gives. The two edge lists are kept apart because the writer stores every
/// resolved edge before the type-member ones (`persist_batch`), so a merge of chunks must keep that split.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PoolChunkOut {
    /// The chunk's references, resolved and not, in input order, with their counts.
    pub result: ResolutionResult,
    /// `create_edges` over `result.resolved`.
    pub edges: Vec<Edge>,
    /// `unresolved_type_member_edges` over `result.unresolved`.
    pub type_member_edges: Vec<Edge>,
}
