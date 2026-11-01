//! `WriterHandles`: the writer's open connections.

use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::{RowStore, SqliteStorage};

/// What an open `SearchWriter` holds: the sidecar file's PersistenceKit connection and the delta tier's Kit store
/// (which keeps a connection of its own on the delta file).
pub(super) struct WriterHandles {
    /// The sidecar's storage, held (never called) because it owns the connection `rows` runs on.
    pub(super) _storage: SqliteStorage,
    /// The Kit's row interface on the sidecar file.
    pub(super) rows: Arc<dyn RowStore>,
    /// The delta tier's postings.
    pub(super) delta: InvertedIndexStore,
}
