//! `InsertionMap::get`.

use super::InsertionMap;

impl<V> InsertionMap<V> {
    /// The value stored under `key`.
    pub(crate) fn get(&self, key: &str) -> Option<&V> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}
