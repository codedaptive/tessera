//! `SearchReader::is_current`.

use super::search_reader::SearchReader;

impl SearchReader {
    /// Whether the sidecar is current for `store`: after a generation check (`refresh`), stamped with its
    /// `Store::content_revision` (`store_revision`). `Ok(false)` is a sidecar that reads but vouches for another
    /// revision, or for none. An error is a sidecar that cannot be read (`refresh`'s), or `store`'s counter failing
    /// to read.
    ///
    /// Callers pass the store whose counter the sidecar is stamped from: on an overlay, the bottom base store, never
    /// an overlay handle, whose `content_revision` answers the overlay's own counter.
    pub fn is_current(&mut self, store: &::store::Store) -> Result<bool, String> {
        self.refresh()?;
        let content_revision = store
            .content_revision()
            .map_err(|err| format!("search sidecar: reading the store's content revision: {err}"))?;
        Ok(self.store_revision() == Some(content_revision))
    }
}
