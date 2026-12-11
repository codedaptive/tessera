//! `SearchWriter::stamp`.

use super::search_writer::SearchWriter;

impl SearchWriter {
    /// Record that the sidecar matches the store at `revision`, naming no counter as its basis: the marker is cleared,
    /// so `stamped` answers `revision` while `stamped_content_revision` and `SearchReader::store_revision` answer
    /// `None` (only `stamp_content_revision` records a `Store::content_revision` stamp). Inside a batch the stamp is
    /// held and written by `commit`, so a dropped batch keeps the previous stamp; outside one it is written at once,
    /// in its own statement. A batch committed without a stamp keeps the previous one, and a rebuild clears it:
    /// neither then claims a revision it was not told.
    ///
    /// An error, writing nothing, for a revision past `i64::MAX` (SQLite's largest integer), and outside a batch for a
    /// sidecar with no corpus yet (no rebuild and no commit): a stamp there would make a reader take an empty corpus
    /// for a real one.
    pub fn stamp(&mut self, revision: u64) -> Result<(), String> {
        self.write_stamp(revision, false)
    }
}
