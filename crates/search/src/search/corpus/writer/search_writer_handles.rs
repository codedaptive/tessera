//! `SearchWriter::handles`: the writer's connections, reopened after a discard.

use super::open_writer_handles::open_writer_handles;
use super::search_writer::SearchWriter;
use super::writer_handles::WriterHandles;

impl SearchWriter {
    /// The open connections, opening (and so creating) the sidecar again when `discard` or a failed commit closed
    /// them.
    pub(super) fn handles(&mut self) -> Result<&WriterHandles, String> {
        let handles = match self.handles.take() {
            Some(handles) => handles,
            None => open_writer_handles(&self.sidecar)?,
        };
        Ok(self.handles.insert(handles))
    }
}
