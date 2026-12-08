//! `SearchWriter::stamped`.

use super::admit_writer_sidecar::admit_writer_sidecar;
use super::search_writer::SearchWriter;
use crate::search::corpus::read_search_meta::read_search_meta;

impl SearchWriter {
    /// The store revision the last committed stamp wrote (`stamp`), read from the sidecar: `None` when none was
    /// written since the last rebuild, or there is no corpus yet. A stamp held by an open batch is not read until its
    /// `commit`. With the writer's connections open it reads through them; with none open (no write since `open`, or
    /// after `discard` or a failed commit) it reads the sidecar read-only (`admit_writer_sidecar`), creating and
    /// writing nothing, and refuses a sidecar a newer Tessera wrote.
    pub fn stamped(&mut self) -> Result<Option<u64>, String> {
        let meta = match self.handles.as_ref() {
            Some(handles) => read_search_meta(handles.rows.as_ref())?,
            None => match admit_writer_sidecar(&self.sidecar)? {
                Some(storage) => read_search_meta(storage.row_store().as_ref())?,
                None => None,
            },
        };
        Ok(meta.and_then(|meta| meta.store_revision))
    }
}
