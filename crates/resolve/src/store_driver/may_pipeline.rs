//! `may_pipeline`: whether the next batch may start before this one is written.

use super::parallel_chunks::ChunkOut;
use ::shared::EdgeKind;

/// Whether the batch after the one that gave `out` may go to the pool before `out` is written: only in the
/// dependents phase (`dependents_phase`), and only when neither of `out`'s edge lists holds an `extends` or
/// `implements` edge, the kinds resolution reads back (index.ts:86 `RESOLUTION_READ_EDGE_KINDS`, 2982,
/// 3076-3079). Then the writes change nothing the workers read: the next batch's rows lie above this one's, and no
/// supertype answer moves.
pub(super) fn may_pipeline(dependents_phase: bool, out: &ChunkOut) -> bool {
    dependents_phase
        && !out
            .edges
            .iter()
            .chain(&out.type_member_edges)
            .any(|e| matches!(e.kind, EdgeKind::Extends | EdgeKind::Implements))
}
