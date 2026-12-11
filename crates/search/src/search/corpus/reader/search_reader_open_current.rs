//! `SearchReader::open_current`.

use std::path::Path;

use super::search_reader::SearchReader;

impl SearchReader {
    /// `open`, kept only when the sidecar is current: stamped with `store`'s `Store::content_revision`
    /// (`store_revision`). A sidecar that is not current answers exactly like no sidecar, `Ok(None)`, so text search
    /// falls back as when the sidecar cannot open. An error is `open`'s, or `store`'s counter failing to read.
    ///
    /// Callers pass the store whose counter the sidecar was stamped from: on an overlay, the bottom base store, never
    /// an overlay handle, whose `content_revision` answers the overlay's own counter.
    pub fn open_current(
        db_path: &Path,
        store: &::store::Store,
    ) -> Result<Option<SearchReader>, String> {
        let Some(mut reader) = SearchReader::open(db_path)? else {
            return Ok(None);
        };
        let content_revision = store
            .content_revision()
            .map_err(|err| format!("search sidecar: reading the store's content revision: {err}"))?;
        Ok((reader.store_revision() == Some(content_revision)).then_some(reader))
    }
}
