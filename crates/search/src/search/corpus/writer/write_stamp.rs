//! `SearchWriter::write_stamp`: the body `stamp` and `stamp_content_revision` share.

use super::search_writer::SearchWriter;
use crate::search::corpus::read_search_meta::read_search_meta;
use crate::search::corpus::search_meta::SearchMeta;
use crate::search::corpus::write_search_meta::write_search_meta;

impl SearchWriter {
    /// Set the stamp to `revision` and its basis marker to `content_basis`: held in the open batch for `commit` to
    /// write, or, outside a batch, written at once in its own statement. An error, writing nothing, for a revision past
    /// `i64::MAX` (SQLite's largest integer), and outside a batch for a sidecar with no corpus yet (no rebuild and no
    /// commit): a stamp there would make a reader take an empty corpus for a real one.
    pub(super) fn write_stamp(&mut self, revision: u64, content_basis: bool) -> Result<(), String> {
        if i64::try_from(revision).is_err() {
            return Err(format!(
                "search sidecar: store revision {revision} is past SQLite's integers"
            ));
        }
        if let Some(batch) = self.batch.as_mut() {
            batch.store_revision = Some(revision);
            batch.content_basis = content_basis;
            return Ok(());
        }
        let rows = self.handles()?.rows.as_ref();
        let meta = read_search_meta(rows)?.ok_or_else(|| {
            "search sidecar: nothing to stamp before the first rebuild or commit".to_string()
        })?;
        let stamped = SearchMeta {
            store_revision: Some(revision),
            content_basis,
            ..meta
        };
        write_search_meta(rows, &stamped)
    }
}
