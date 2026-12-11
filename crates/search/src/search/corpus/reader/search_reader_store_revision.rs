//! `SearchReader::store_revision`.

use super::refresh_view::refresh_view;
use super::search_reader::SearchReader;

impl SearchReader {
    /// The `Store::content_revision` the writer last stamped on the sidecar (`SearchWriter::stamp_content_revision`),
    /// after a generation check (`refresh`): the stamp only when its basis marker names that counter. `None` when it
    /// was never stamped, was rebuilt since, was stamped with no basis named (`SearchWriter::stamp`, or a sidecar older
    /// than format 4), or cannot be read now (discarded, or changing through every attempt): in each case the sidecar
    /// vouches for no revision.
    pub fn store_revision(&mut self) -> Option<u64> {
        let meta = refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )
        .ok()?
        .meta;
        meta.store_revision.filter(|_| meta.content_basis)
    }
}
