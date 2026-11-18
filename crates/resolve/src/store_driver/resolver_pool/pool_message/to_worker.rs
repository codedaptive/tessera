//! `ToWorker`: what the pool sends a worker.

use ::shared::UnresolvedReference;

/// A worker's inbox is FIFO, so a `ForgetSupertypes` sent between batches reaches the worker before any chunk of the
/// next batch.
#[derive(Debug)]
pub(crate) enum ToWorker {
    /// Resolve `refs`, chunk `index` of the current batch.
    Chunk { index: usize, refs: Vec<UnresolvedReference> },
    /// Drop the remembered supertype answers of these node ids (`StoreContext::forget_supertypes`).
    ForgetSupertypes(Vec<String>),
}
