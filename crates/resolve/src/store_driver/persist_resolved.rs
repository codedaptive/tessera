//! `persist_resolved`: write one resolved batch's outcome to the store.

use std::collections::HashSet;

use super::add_stats::add_stats;
use super::keep_stored_endpoints::keep_stored_endpoints;
use super::parallel_chunks::ChunkOut;
use super::StoreResolution;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;
use ::store::Store;
use ::store::StoreBatch;
use ::store::StoreError;

/// Writes `resolved`, the outcome of resolving `batch` (the fork's `resolveAndPersistBatched`, per batch):
/// 1. one write of `resolved.edges` followed by `resolved.type_member_edges`, those with a missing end dropped
///    (`keep_stored_endpoints`), so where two are the same edge the store keeps the resolved one;
/// 2. the resolved references' rows deleted by row id, so they leave the pending set and the pending count;
/// 3. the failures parked as failed by row id, each parked as its row in `batch` (the store writes each one's
///    `reference_name_tail`);
/// 4. `resolved.stats` added to `out.stats`, and the write counts to `out`.
///
/// Returns the node ids whose supertype answers these writes change: the sources of the `extends`/`implements`
/// edges written and the from-nodes of the `extends`/`implements` rows deleted. The caller drops those answers from
/// every context that remembers them (`StoreContext::forget_supertypes`, `ResolverPool::forget_supertypes`); this
/// function touches no context. Edges land before their rows go, so a run stopped part way resolves the rest again
/// on the next run.
///
/// Errors: the first store error; the writes before it stay.
pub(super) fn persist_resolved(
    store: &Store,
    batch: &[UnresolvedReference],
    resolved: ChunkOut,
    out: &mut StoreResolution,
) -> Result<Vec<String>, StoreError> {
    let mut edges = resolved.edges;
    edges.extend(resolved.type_member_edges);
    let edges = keep_stored_endpoints(store, edges, &mut out.dropped_edges)?;
    let written = store.write_batch(&StoreBatch {
        edges: &edges,
        ..StoreBatch::default()
    })?;
    out.edges += written.edges;
    out.duplicate_edges += written.duplicate_edges;
    let resolved_ids: Vec<i64> = resolved
        .resolved
        .iter()
        .filter_map(|r| r.original.row_id)
        .collect();
    out.deleted += store.delete_references_by_row_id(&resolved_ids)?;
    let failed_ids: HashSet<i64> = resolved.unresolved.iter().filter_map(|r| r.row_id).collect();
    let failed: Vec<UnresolvedReference> = batch
        .iter()
        .filter(|r| r.row_id.is_some_and(|id| failed_ids.contains(&id)))
        .cloned()
        .collect();
    out.parked += store.park_references(&failed)?;
    add_stats(&mut out.stats, &resolved.stats);
    let wrote = edges.iter().filter(|e| is_supertype_edge(e.kind)).map(|e| e.source.clone());
    let deleted = resolved.resolved.into_iter().map(|r| r.original).filter(|r| {
        matches!(r.reference_kind, ReferenceKind::Edge(kind) if is_supertype_edge(kind))
    });
    Ok(wrote.chain(deleted.map(|r| r.from_node_id)).collect())
}

/// Whether an edge of `kind` is one `get_supertype_nodes` reads.
fn is_supertype_edge(kind: EdgeKind) -> bool {
    matches!(kind, EdgeKind::Extends | EdgeKind::Implements)
}
