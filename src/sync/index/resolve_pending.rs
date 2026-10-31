//! `resolve_pending`: resolve the store's pending references, write their edges and park the failures.

use std::collections::HashSet;

use super::ResolutionOutcome;
use crate::resolve::context::ResolutionContext;
use crate::resolve::driver::{ImportStrategy, ReferenceResolver};
use crate::shared::UnresolvedReference;
use crate::store::{Store, StoreBatch, StoreError};

/// The resolution step of a cold build (the fork's `resolveAndPersist`, batch by batch): every pending reference in
/// `store`, read `batch_size` at a time in row id order, resolved through `crate::resolve`'s driver over `ctx` (with
/// `imports` asked first when given), the edges of the resolved ones written in one transaction per batch, and the
/// unresolved ones parked as failed by row id. `progress` gets the running count of references tried. The edge count
/// is what the store wrote: an edge it already holds is kept and not counted again.
///
/// The resolved references themselves stay in the store as pending: the store has no call to delete references by
/// row id yet, so a second run tries them again and writes no new edge for them.
pub fn resolve_pending(
    store: &Store,
    ctx: &dyn ResolutionContext,
    imports: Option<&dyn ImportStrategy>,
    batch_size: usize,
    progress: &mut dyn FnMut(usize),
) -> Result<ResolutionOutcome, StoreError> {
    let resolver = match imports {
        Some(imports) => ReferenceResolver::new(ctx).with_imports(imports),
        None => ReferenceResolver::new(ctx),
    };
    let (mut after, mut references, mut resolved, mut unresolved, mut edges) = (0, 0, 0, 0, 0);
    loop {
        let batch = store.pending_references_after(after, batch_size.max(1), None)?;
        let Some(last) = batch.last().and_then(|r| r.row_id) else {
            break;
        };
        after = last;
        let result = resolver.resolve_all(&batch);
        let made = resolver.create_edges(&result.resolved);
        let written = store.write_batch(&StoreBatch {
            edges: &made,
            ..StoreBatch::default()
        })?;
        let failed_ids: HashSet<i64> = result.unresolved.iter().filter_map(|r| r.row_id).collect();
        let failed: Vec<UnresolvedReference> = batch
            .iter()
            .filter(|r| r.row_id.is_some_and(|id| failed_ids.contains(&id)))
            .cloned()
            .collect();
        store.park_references(&failed)?;
        references += batch.len();
        resolved += result.resolved.len();
        unresolved += result.unresolved.len();
        edges += written.edges;
        progress(references);
    }
    Ok(ResolutionOutcome::Ran {
        references,
        resolved,
        unresolved,
        edges,
    })
}
