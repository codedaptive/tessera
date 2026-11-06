//! `SearchWriter::begin`.

use super::search_writer::SearchWriter;
use crate::tools::search::corpus::read_search_meta::read_search_meta;

impl SearchWriter {
    /// Start a sync batch: one transaction on the sidecar and one on the delta tier, both holding SQLite's write lock
    /// until `commit`. A batch still open from an earlier `begin` is rolled back first.
    pub fn begin(&mut self) -> Result<(), String> {
        self.abort_batch();
        let handles = self.handles()?;
        handles
            .rows
            .begin_transaction()
            .map_err(|err| format!("search sidecar: begin: {err}"))?;
        if let Err(err) = handles.delta.begin_batch() {
            let _ = handles.rows.rollback_transaction();
            return Err(format!("search sidecar: begin on the delta tier: {err}"));
        }
        let meta = read_search_meta(handles.rows.as_ref());
        match meta {
            Ok(meta) => {
                self.batch = Some(meta.unwrap_or_default());
                Ok(())
            }
            Err(err) => {
                let _ = handles.delta.rollback_batch();
                let _ = handles.rows.rollback_transaction();
                Err(err)
            }
        }
    }
}
