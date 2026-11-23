//! `SearchWriter::rebuild`.

use super::search_writer::SearchWriter;
use ::shared::Node;

impl SearchWriter {
    /// `rebuild_with_progress` with no progress callback.
    pub fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        self.rebuild_with_progress(nodes, &mut || {})
    }
}
