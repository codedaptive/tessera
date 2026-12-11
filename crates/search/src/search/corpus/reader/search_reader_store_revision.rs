//! `SearchReader::store_revision`.

use super::refresh_view::refresh_view;
use super::search_reader::SearchReader;

impl SearchReader {
    /// The store revision the writer last stamped on the sidecar (`SearchWriter::stamp` or
    /// `SearchWriter::stamp_content_revision`; the basis marker is not consulted), after a generation check
    /// (`refresh`). `None` when it was never stamped, was rebuilt since, is a format-1 sidecar, or cannot be read now
    /// (discarded, or changing through every attempt): in each case the sidecar vouches for no revision.
    pub fn store_revision(&mut self) -> Option<u64> {
        refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )
        .ok()?
        .meta
        .store_revision
    }
}
