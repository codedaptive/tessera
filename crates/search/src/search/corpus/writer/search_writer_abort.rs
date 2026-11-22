//! `SearchWriter::abort_batch`: drop an open batch.

use super::search_writer::SearchWriter;

impl SearchWriter {
    /// Drop the open batch, if any: its held calls are discarded and nothing of it is kept. Neither file has a
    /// transaction open between `begin` and `commit`, so there is nothing to roll back.
    pub(super) fn abort_batch(&mut self) {
        self.batch = None;
        self.begin_meta = None;
        self.pending.clear();
    }
}
