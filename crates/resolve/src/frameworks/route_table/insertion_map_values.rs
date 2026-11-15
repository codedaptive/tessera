//! `InsertionMap::values`.

use super::InsertionMap;

impl<V> InsertionMap<V> {
    /// Every value, in insertion order.
    pub(crate) fn values(&self) -> impl Iterator<Item = &V> {
        self.entries.iter().map(|(_, v)| v)
    }
}
