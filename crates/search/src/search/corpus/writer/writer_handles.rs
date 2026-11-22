//! `WriterHandles`: the writer's open connections.

use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::{RowStore, Storage};

/// What an open `SearchWriter` holds: the sidecar file's PersistenceKit connection, the delta file's, and the delta
/// tier's Kit store, which runs on the delta file's connection.
pub(super) struct WriterHandles {
    /// The sidecar's storage: it owns the connection `rows` runs on, and its `transaction` (`run_in_transaction`)
    /// runs the writes `commit` and `rebuild` make on that same connection.
    pub(super) storage: Arc<dyn Storage>,
    /// The Kit's row interface on the sidecar file (`storage.row_store()`), for reads and single-statement writes.
    pub(super) rows: Arc<dyn RowStore>,
    /// The delta file's storage, the one `delta` runs on: `commit` opens its transaction on it and posts through
    /// that transaction's row store (`InvertedIndexStore::index_into`).
    pub(super) delta_storage: Arc<dyn Storage>,
    /// The delta tier's postings.
    pub(super) delta: InvertedIndexStore,
}
