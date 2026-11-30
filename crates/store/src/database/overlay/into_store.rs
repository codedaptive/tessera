//! `LayeredStore::into_store`: the overlay write handle, a `Store` that answers for the whole stack.

use std::sync::Mutex;

use super::layered_store::LayeredStore;
use crate::database::base::connection::Connection;
use crate::database::base::store::Store;
use crate::database::wal::wal_heal_thread::WalHealThread;

impl LayeredStore {
    /// This stack as a `Store`, so code that runs on `&Store` (sync's engine) runs on an overlay. Every `Store`
    /// method with a counterpart on the layered read traits (`IndexRead`, `SegmentVocabReads`, `SyncReads`) answers
    /// the stack's merged view through that trait's `LayeredStore` impl, and every one with a counterpart on the
    /// write traits (`FileWrites`, `EdgeWrites`, `ReferenceWrites`, `MetadataWrites`, `SynthesisWrites`) writes the
    /// overlay only, never the base (`max_edge_id`, a read, answers the overlay's own watermark), as do the segment
    /// vocabulary's heal, clear and prune. Refused with
    /// `StoreError::RowIdOnOverlay`, since a base row id is never written into an overlay: the writes that name rows
    /// by row id (`replace_edges_with_references`, `persist_resolve_batch`, `park_references`, `delete_edges_by_id`,
    /// `delete_references_by_row_id`) and the two reads whose answer is those row ids
    /// (`resolution_edges_by_source_language`, `resolution_edges_by_target_name`). Any other `Store` method answers
    /// the overlay file alone. The handle has the overlay's path, writability and busy timeout, and its connection is
    /// the overlay's (`Store::lock_connection`); it starts no WAL heal of its own. `Store::close` on it closes the
    /// overlay.
    pub fn into_store(self) -> Store {
        let overlay = &self.overlay;
        let connection = Connection {
            storage: overlay.storage(),
            rows: overlay.rows(),
        };
        Store {
            connection: Mutex::new(connection),
            path: overlay.path.clone(),
            writable: overlay.writable,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            busy_timeout_secs: overlay.busy_timeout_secs,
            wal_heal: WalHealThread::idle(),
            layer: Some(Box::new(self)),
        }
    }
}
