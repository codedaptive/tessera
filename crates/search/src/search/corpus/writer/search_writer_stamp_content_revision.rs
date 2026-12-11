//! `SearchWriter::stamp_content_revision`.

use super::search_writer::SearchWriter;

impl SearchWriter {
    /// Record that the sidecar matches the store at `content_revision` (`Store::content_revision`) and mark the stamp
    /// as taken from that counter, so `stamped_content_revision` and `SearchReader::store_revision` answer it. Inside a
    /// batch the stamp and marker are held and written by `commit`, so a dropped batch keeps the previous ones; outside
    /// one they are written at once, in their own statement. A batch committed without a stamp keeps the previous
    /// one, a later `stamp` clears the marker, and a rebuild clears both.
    ///
    /// An error, writing nothing, for a revision past `i64::MAX` (SQLite's largest integer), and outside a batch for a
    /// sidecar with no corpus yet (no rebuild and no commit): a stamp there would make a reader take an empty corpus
    /// for a real one.
    pub fn stamp_content_revision(&mut self, content_revision: u64) -> Result<(), String> {
        self.write_stamp(content_revision, true)
    }
}
