//! `WriterHandles`: the writer's open connections.

use std::sync::Arc;

use persistence_kit::{RowStore, Storage};

use super::delta_handles::DeltaHandles;

/// What an open `SearchWriter` holds: the sidecar file's PersistenceKit connection and, once opened, the delta
/// tier's (`DeltaHandles`).
pub(super) struct WriterHandles {
    /// The sidecar's storage: it owns the connection `rows` runs on, and its `transaction` (`run_in_transaction`)
    /// runs the writes `commit` and `rebuild` make on that same connection.
    pub(super) storage: Arc<dyn Storage>,
    /// The Kit's row interface on the sidecar file (`storage.row_store()`), for reads and single-statement writes.
    pub(super) rows: Arc<dyn RowStore>,
    /// The delta tier: `None` until the first `commit` opens (and so creates) it, or `rebuild` opens an existing
    /// delta file to empty it (`open_delta`).
    pub(super) delta: Option<DeltaHandles>,
}
