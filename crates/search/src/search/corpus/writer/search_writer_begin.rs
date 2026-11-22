//! `SearchWriter::begin`.

use super::search_writer::SearchWriter;
use crate::search::corpus::read_search_meta::read_search_meta;

impl SearchWriter {
    /// Start a sync batch: read the sidecar's meta, which the batch's totals start from and `commit` checks is still
    /// there. Neither file is locked until `commit`, which opens both transactions. A batch still open from an
    /// earlier `begin` is dropped first.
    pub fn begin(&mut self) -> Result<(), String> {
        self.abort_batch();
        let handles = self.handles()?;
        let meta = read_search_meta(handles.rows.as_ref())?.unwrap_or_default();
        self.batch = Some(meta);
        self.begin_meta = Some(meta);
        self.pending.clear();
        Ok(())
    }
}
