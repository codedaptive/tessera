//! `SearchWriter::stamp`.

use super::search_writer::SearchWriter;
use crate::tools::search::corpus::read_search_meta::read_search_meta;
use crate::tools::search::corpus::search_meta::SearchMeta;
use crate::tools::search::corpus::write_search_meta::write_search_meta;

impl SearchWriter {
    /// Record that the sidecar matches the store at `revision` (`Store::revision`), so a reader can tell whether it
    /// is in step with the store (`SearchReader::store_revision`). Inside a batch the stamp is held and written by
    /// `commit`, so a rolled-back batch keeps the previous stamp; outside one it is written at once, in its own
    /// statement. A batch committed without a stamp keeps the previous one, and a rebuild clears it: neither then
    /// claims a revision it was not told.
    ///
    /// An error, writing nothing, for a revision past `i64::MAX` (SQLite's largest integer), and outside a batch for a
    /// sidecar with no corpus yet (no rebuild and no commit): a stamp there would make a reader take an empty corpus
    /// for a real one.
    pub fn stamp(&mut self, revision: u64) -> Result<(), String> {
        if i64::try_from(revision).is_err() {
            return Err(format!(
                "search sidecar: store revision {revision} is past SQLite's integers"
            ));
        }
        if let Some(batch) = self.batch.as_mut() {
            batch.store_revision = Some(revision);
            return Ok(());
        }
        let rows = self.handles()?.rows.as_ref();
        let meta = read_search_meta(rows)?.ok_or_else(|| {
            "search sidecar: nothing to stamp before the first rebuild or commit".to_string()
        })?;
        let stamped = SearchMeta {
            store_revision: Some(revision),
            ..meta
        };
        write_search_meta(rows, &stamped)
    }
}
