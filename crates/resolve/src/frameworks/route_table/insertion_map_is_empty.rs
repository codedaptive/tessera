//! `InsertionMap::is_empty`.

use super::InsertionMap;

impl<V> InsertionMap<V> {
    /// True when the map holds no entry.
    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
