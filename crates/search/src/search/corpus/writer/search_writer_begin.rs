//! `SearchWriter::begin`.

use super::search_writer::SearchWriter;
use crate::search::corpus::read_search_meta::read_search_meta;

impl SearchWriter {
    /// Start a sync batch: open the delta tier's batch and read the sidecar's meta, which the batch's totals start
    /// from and `commit` checks is still there. The sidecar opens no transaction here; `commit` takes its write lock.
    /// A batch still open from an earlier `begin` is rolled back first.
    pub fn begin(&mut self) -> Result<(), String> {
        self.abort_batch();
        let handles = self.handles()?;
        handles
            .delta
            .begin_batch()
            .map_err(|err| format!("search sidecar: begin on the delta tier: {err}"))?;
        let meta = match read_search_meta(handles.rows.as_ref()) {
            Ok(meta) => meta.unwrap_or_default(),
            Err(err) => {
                let _ = handles.delta.rollback_batch();
                return Err(err);
            }
        };
        self.batch = Some(meta);
        self.begin_meta = Some(meta);
        self.pending.clear();
        Ok(())
    }
}
