//! `SearchWriter::abort_batch`: roll back an open batch.

use super::search_writer::SearchWriter;

impl SearchWriter {
    /// Drop the open batch, if any: its held calls are discarded and the delta tier's batch is rolled back; nothing
    /// of it is kept. The sidecar has no transaction open between `begin` and `commit`, so there is nothing to roll
    /// back there. Best-effort: the Kit reports no rollback error worth acting on, and a delta connection whose
    /// rollback failed is closed by the next `discard` or when the writer is dropped, which rolls back too.
    pub(super) fn abort_batch(&mut self) {
        if self.batch.take().is_none() {
            return;
        }
        self.begin_meta = None;
        self.pending.clear();
        if let Some(handles) = &self.handles {
            let _ = handles.delta.rollback_batch();
        }
    }
}
