//! `persist_batch`: resolve one batch of stored references and write what it gives.

use std::collections::HashSet;

use super::add_stats::add_stats;
use super::keep_stored_endpoints::keep_stored_endpoints;
use super::StoreResolution;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;
use ::store::Store;
use ::store::StoreBatch;
use ::store::StoreError;

/// Resolves `batch` and writes the outcome (the fork's `resolveAndPersistBatched`, per batch):
/// 1. one write of the resolved references' edges followed by the `references` edges a Swift `Type.member()`
///    failure still gives, so where two are the same edge the store keeps the resolved one;
/// 2. the resolved references' rows deleted by row id, so they leave the pending set and the pending count;
/// 3. the failures parked as failed by row id (the store writes each one's `reference_name_tail`);
/// 4. the context's remembered supertype answers dropped for the sources of the `extends`/`implements` edges
///    written and the from-nodes of the `extends`/`implements` rows deleted, the only answers these writes change
///    (`StoreContext::forget_supertypes`), so the next batch reads them from the store.
///
/// The fork writes the type-member edges last, after parking; nothing reads in between, so the stored result is
/// the same. Edges land before their rows go, so a run stopped part way resolves the rest again on the next run. A
/// store error any read met while resolving is returned before anything is written.
///
/// `progress` is called from inside the batch while it resolves, at every 100th reference tried and strictly below
/// the batch's end, with the run's cumulative count (`out.stats.total` before the batch plus the references tried
/// in it), before the batch's writes; reporting the batch's end is the caller's, after this returns.
pub(super) fn persist_batch(
    store: &Store,
    ctx: &StoreContext<'_>,
    resolver: &ReferenceResolver<'_>,
    batch: &[UnresolvedReference],
    out: &mut StoreResolution,
    progress: &mut dyn FnMut(usize),
) -> Result<(), StoreError> {
    let base = out.stats.total;
    let result = resolver.resolve_all_with_progress(batch, &mut |n| progress(base + n));
    let mut edges = resolver.create_edges(&result.resolved);
    edges.extend(resolver.unresolved_type_member_edges(&result.unresolved));
    if let Some(err) = ctx.take_error() {
        return Err(err);
    }
    let edges = keep_stored_endpoints(store, edges, &mut out.dropped_edges)?;
    let written = store.write_batch(&StoreBatch {
        edges: &edges,
        ..StoreBatch::default()
    })?;
    out.edges += written.edges;
    out.duplicate_edges += written.duplicate_edges;
    let resolved_ids: Vec<i64> = result
        .resolved
        .iter()
        .filter_map(|r| r.original.row_id)
        .collect();
    out.deleted += store.delete_references_by_row_id(&resolved_ids)?;
    let failed_ids: HashSet<i64> = result.unresolved.iter().filter_map(|r| r.row_id).collect();
    let failed: Vec<UnresolvedReference> = batch
        .iter()
        .filter(|r| r.row_id.is_some_and(|id| failed_ids.contains(&id)))
        .cloned()
        .collect();
    out.parked += store.park_references(&failed)?;
    let wrote = edges.iter().filter(|e| is_supertype_edge(e.kind)).map(|e| e.source.as_str());
    let deleted = result.resolved.iter().map(|r| &r.original).filter(|r| {
        matches!(r.reference_kind, ReferenceKind::Edge(kind) if is_supertype_edge(kind))
    });
    ctx.forget_supertypes(wrote.chain(deleted.map(|r| r.from_node_id.as_str())));
    add_stats(&mut out.stats, &result.stats);
    Ok(())
}

/// Whether an edge of `kind` is one `get_supertype_nodes` reads.
fn is_supertype_edge(kind: EdgeKind) -> bool {
    matches!(kind, EdgeKind::Extends | EdgeKind::Implements)
}
