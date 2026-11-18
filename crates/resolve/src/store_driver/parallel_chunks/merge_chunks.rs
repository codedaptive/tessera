//! `merge_chunks`: the workers' chunk results joined into one.

use super::chunk_out::ChunkOut;
use crate::store_driver::add_stats::add_stats;

/// Joins `chunks`, each tagged with its chunk index, in chunk order rather than arrival order (the fork's
/// `resolveBatch` concatenates its chunk promises in order): each of the four lists is concatenated on its own and
/// the stats are summed.
///
/// Concatenated per-chunk type-member edges equal one pass over the whole batch because the chunks are file-aligned
/// (`plan_chunks`): that pass drops repeats keyed by from-node, target, line and column, which never span two files.
pub(crate) fn merge_chunks(mut chunks: Vec<(usize, ChunkOut)>) -> ChunkOut {
    chunks.sort_by_key(|(index, _)| *index);
    chunks.into_iter().fold(ChunkOut::default(), |mut merged, (_, chunk)| {
        merged.resolved.extend(chunk.resolved);
        merged.unresolved.extend(chunk.unresolved);
        merged.edges.extend(chunk.edges);
        merged.type_member_edges.extend(chunk.type_member_edges);
        add_stats(&mut merged.stats, &chunk.stats);
        merged
    })
}
