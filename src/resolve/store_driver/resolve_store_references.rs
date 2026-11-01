//! `resolve_store_references`: resolve every pending reference in the store and persist the outcome.

use super::persist_batch::persist_batch;
use super::StoreResolution;
use crate::resolve::driver::{ImportStrategy, ReferenceResolver};
use crate::resolve::store_context::StoreContext;
use crate::store::{Store, StoreError};

/// Resolves the store's pending references over `ctx` (a `StoreContext` on the same `store`), with `imports` asked
/// first when given, and persists each batch before reading on (the fork's `resolveAndPersistBatched`, the core).
///
/// Two phases, each a keyset walk of at most `batch_size` pending rows above the last row id read
/// (`pending_references_after`, the fork's `getUnresolvedReferencesBatchAfter`): first the prerequisites (`imports`,
/// `extends`, `implements`), then from row id 0 again every other kind. So every supertype edge is stored, and
/// every unresolved supertype reference is all that is left of the node's supertype rows, before a reference that
/// walks them resolves, whatever order the rows were stored in (fork #1577). Each batch: `persist_batch`, which
/// deletes the resolved rows and parks the rest, so after a completed run `counts.pending_references` is 0. A row
/// a batch removes is at or below the walk's last row id, so the walk neither skips nor repeats a row.
///
/// Errors: the first store error, after the batches before it were persisted.
pub fn resolve_store_references(
    store: &Store,
    ctx: &StoreContext<'_>,
    imports: Option<&dyn ImportStrategy>,
    batch_size: usize,
) -> Result<StoreResolution, StoreError> {
    let resolver = match imports {
        Some(imports) => ReferenceResolver::new(ctx).with_imports(imports),
        None => ReferenceResolver::new(ctx),
    };
    let mut out = StoreResolution::default();
    for prerequisites in [true, false] {
        let mut after = 0;
        loop {
            let batch =
                store.pending_references_after(after, batch_size.max(1), Some(prerequisites))?;
            let Some(last) = batch.last().and_then(|r| r.row_id) else {
                break;
            };
            after = last;
            persist_batch(store, ctx, &resolver, &batch, &mut out)?;
        }
    }
    out.counts = store.counts()?;
    Ok(out)
}
