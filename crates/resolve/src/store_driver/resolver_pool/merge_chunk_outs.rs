//! `merge_chunk_outs`: a batch's chunk outputs as one.

use super::super::add_stats::add_stats;
use super::ChunkOut;

/// Concatenates `outs` in the order given (the caller gives chunk-index order): resolved, unresolved, edges and
/// type-member edges each in turn, counts summed (`by_method` key by key), as the fork's merge
/// (resolver-pool.ts:359-366).
///
/// Concatenated per-chunk type-member edges equal one pass over the whole batch because the chunks are
/// file-aligned: that pass drops repeats keyed by from-node, target, line and column, which never span two files.
pub(super) fn merge_chunk_outs(outs: impl IntoIterator<Item = ChunkOut>) -> ChunkOut {
    let mut all = ChunkOut::default();
    for out in outs {
        all.result.resolved.extend(out.result.resolved);
        all.result.unresolved.extend(out.result.unresolved);
        add_stats(&mut all.result.stats, &out.result.stats);
        all.edges.extend(out.edges);
        all.type_member_edges.extend(out.type_member_edges);
    }
    all
}
