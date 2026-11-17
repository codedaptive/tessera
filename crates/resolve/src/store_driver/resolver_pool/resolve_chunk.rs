//! `resolve_chunk`: one chunk resolved in slices, with a tick after each.

use super::super::add_stats::add_stats;
use super::ChunkOut;
use crate::driver::ReferenceResolver;
use ::resolve_base::types::ResolutionResult;
use ::shared::UnresolvedReference;

/// References resolved between two ticks. The ticks are liveness pulses as well as progress: the caller's watchdog
/// counts them, so a slow chunk must keep pulsing while it runs, not report once at its end.
const TICK_EVERY: usize = 64;

/// Resolves `refs` in input order, `TICK_EVERY` at a time with `resolve_all`, calling `tick(slice length)` after each
/// slice; the slices' results are concatenated and their counts summed (`by_method` key by key).
///
/// Slicing gives the same answer as one `resolve_all` over the chunk only because a store batch holds one phase
/// (`drive_phases`: prerequisites, then everything else), so `resolve_all`'s prerequisite-first partition never
/// moves a reference across a slice boundary. The edges are computed once over the whole chunk, not per slice:
/// `unresolved_type_member_edges` drops repeats with a set over its whole input, so it must see every failure of the
/// chunk at once.
pub(super) fn resolve_chunk(
    resolver: &ReferenceResolver<'_>,
    refs: &[UnresolvedReference],
    tick: &mut dyn FnMut(usize),
) -> ChunkOut {
    let mut result = ResolutionResult::default();
    for slice in refs.chunks(TICK_EVERY) {
        let part = resolver.resolve_all(slice);
        result.resolved.extend(part.resolved);
        result.unresolved.extend(part.unresolved);
        add_stats(&mut result.stats, &part.stats);
        tick(slice.len());
    }
    ChunkOut {
        edges: resolver.create_edges(&result.resolved),
        type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved),
        result,
    }
}
