//! `resolve_store_references_with_progress`: `resolve_store_references`, reporting after each batch.

use super::persist_batch::persist_batch;
use super::StoreResolution;
use ::resolve_base::driver::ImportStrategy;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::store::Store;
use ::store::StoreError;

/// `resolve_store_references`, with `progress` called after each persisted batch with the number of references
/// tried so far in the run (both phases together), so a build can report its `Resolving` phase as it goes (the
/// fork's `resolveAndPersistBatched` `onProgress`).
///
/// Errors: the first store error, after the batches before it were persisted and reported.
pub fn resolve_store_references_with_progress(
    store: &Store,
    ctx: &StoreContext<'_>,
    imports: Option<&dyn ImportStrategy>,
    batch_size: usize,
    progress: &mut dyn FnMut(usize),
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
            progress(out.stats.total);
        }
    }
    out.counts = store.counts()?;
    Ok(out)
}
