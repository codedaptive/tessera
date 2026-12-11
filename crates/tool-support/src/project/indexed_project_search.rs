//! `IndexedProject::search`.

use std::sync::{MutexGuard, PoisonError};

use ::search::search::corpus::SearchReader;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// The search sidecar's reader, held for the caller's search (a `SearchReader` answers one call at a time): the
    /// sidecar of `search_path`, the project's own index, or the bottom index's on an overlay, which has none.
    /// While there is none, this tries to open one first (`SearchReader::open_current` against `base` on an overlay,
    /// else the graph's store), which costs a file check while there is no file: `Ok` holding `None` is no current
    /// sidecar (search by LIKE and fuzzy only, as the fork with FTS5 unavailable), and an error is a sidecar or content
    /// revision that cannot be read, which the caller reports or searches without.
    pub fn search(&self) -> Result<MutexGuard<'_, Option<SearchReader>>, String> {
        let mut slot = self.search.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            let store = self.base.as_ref().unwrap_or_else(|| self.graph.store());
            *slot = SearchReader::open_current(&self.search_path, store)?;
        }
        Ok(slot)
    }
}
