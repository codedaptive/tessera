//! `SearchWriter::abort_batch`: roll back an open batch.

use super::search_writer::SearchWriter;

impl SearchWriter {
    /// Roll back the open batch, if any, on both connections; nothing of it is kept. Best-effort: the Kits report no
    /// rollback error worth acting on, and a connection whose rollback failed is closed by the next `discard` or
    /// when the writer is dropped, which rolls back too.
    pub(super) fn abort_batch(&mut self) {
        if self.batch.take().is_none() {
            return;
        }
        if let Some(handles) = &self.handles {
            let _ = handles.delta.rollback_batch();
            let _ = handles.rows.rollback_transaction();
        }
    }
}
