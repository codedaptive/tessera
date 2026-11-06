//! `SearchReader::refresh`: the generation check.

use super::refresh_view::refresh_view;
use super::search_reader::SearchReader;

impl SearchReader {
    /// Bring the reader up to the sidecar's current generations (`refresh_view`): unchanged generations cost one row
    /// read, and only a tier whose generation changed is loaded again. Every other call does this first; calling it
    /// alone loads a new tier ahead of the next search.
    ///
    /// An error when the sidecar was discarded (open a new reader, which answers `None` until the writer has a corpus
    /// again) or kept changing through every attempt.
    pub fn refresh(&mut self) -> Result<(), String> {
        refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )
        .map(|_| ())
    }
}
