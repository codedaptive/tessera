//! `DeltaHandles`: the writer's open delta tier.

use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::Storage;

/// The delta file's PersistenceKit connection and the delta tier's Kit store, which runs on that connection.
pub(super) struct DeltaHandles {
    /// The delta file's storage, the one `store` runs on: `commit` opens its transaction on it and posts through
    /// that transaction's row store (`InvertedIndexStore::index_into`).
    pub(super) storage: Arc<dyn Storage>,
    /// The delta tier's postings.
    pub(super) store: InvertedIndexStore,
}
