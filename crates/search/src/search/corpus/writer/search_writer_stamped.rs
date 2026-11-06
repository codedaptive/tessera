//! `SearchWriter::stamped`.

use super::search_writer::SearchWriter;
use crate::tools::search::corpus::read_search_meta::read_search_meta;

impl SearchWriter {
    /// The store revision the last committed stamp wrote (`stamp`), read from the sidecar: `None` when none was
    /// written since the last rebuild, or there is no corpus yet. A stamp held by an open batch is not read until its
    /// `commit`. Opens the connections again when `discard` or a failed commit closed them (creating an empty sidecar,
    /// which has no stamp).
    pub fn stamped(&mut self) -> Result<Option<u64>, String> {
        let rows = self.handles()?.rows.as_ref();
        Ok(read_search_meta(rows)?.and_then(|meta| meta.store_revision))
    }
}
