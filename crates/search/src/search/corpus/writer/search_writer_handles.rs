//! `SearchWriter::handles`: the writer's sidecar connection, opened by the first call that writes.

use super::open_writer_handles::open_writer_handles;
use super::search_writer::SearchWriter;
use super::writer_handles::WriterHandles;

impl SearchWriter {
    /// The open connections, opening (and so creating, or migrating) the sidecar when none are open: `open` opens
    /// none, so the first call that writes opens them here, as does the next one after `discard` or a failed commit
    /// closed them. Only the sidecar connection is opened here; the delta tier is opened by `commit`, and by `rebuild`
    /// to empty it.
    pub(super) fn handles(&mut self) -> Result<&WriterHandles, String> {
        let handles = match self.handles.take() {
            Some(handles) => handles,
            None => open_writer_handles(&self.sidecar)?,
        };
        Ok(self.handles.insert(handles))
    }
}
