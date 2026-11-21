//! `ToWorker`: what the pool sends a worker.

use ::shared::UnresolvedReference;

/// A worker's inbox is FIFO, so a `ForgetSupertypes` reaches the worker before any chunk sent after it, whichever
/// batch that chunk belongs to.
#[derive(Debug)]
pub(crate) enum ToWorker {
    /// Resolve `refs`, chunk `index` of the begun batch numbered `batch`; the worker's answers repeat `batch`.
    Chunk { batch: u64, index: usize, refs: Vec<UnresolvedReference> },
    /// Drop the remembered supertype answers of these node ids (`StoreContext::forget_supertypes`).
    ForgetSupertypes(Vec<String>),
}
