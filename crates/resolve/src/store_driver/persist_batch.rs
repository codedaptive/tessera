//! `persist_batch`: resolve one batch of stored references and write what it gives.

use super::parallel_chunks::ChunkOut;
use super::persist_resolved::persist_resolved;
use super::StoreResolution;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::shared::UnresolvedReference;
use ::store::Store;
use ::store::StoreError;

/// Resolves `batch` with `resolver` and writes the outcome (the fork's `resolveAndPersistBatched`, per batch):
/// the resolved references' edges and the `references` edges a Swift `Type.member()` failure still gives, the
/// resolved rows deleted and the failures parked (`persist_resolved`); then the context's remembered supertype
/// answers dropped for the nodes whose supertype edges or rows those writes changed
/// (`StoreContext::forget_supertypes`), so the next batch reads them from the store.
///
/// Returns those node ids, so a caller with other contexts (the resolver pool's workers) can drop them there too.
///
/// The fork writes the type-member edges last, after parking; nothing reads in between, so the stored result is
/// the same. A store error any read met while resolving is returned before anything is written.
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
) -> Result<Vec<String>, StoreError> {
    let base = out.stats.total;
    let result = resolver.resolve_all_with_progress(batch, &mut |n| progress(base + n));
    let resolved = ChunkOut {
        edges: resolver.create_edges(&result.resolved),
        type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved),
        resolved: result.resolved,
        unresolved: result.unresolved,
        stats: result.stats,
    };
    if let Some(err) = ctx.take_error() {
        return Err(err);
    }
    let ids = persist_resolved(store, batch, resolved, out)?;
    ctx.forget_supertypes(ids.iter().map(String::as_str));
    Ok(ids)
}
