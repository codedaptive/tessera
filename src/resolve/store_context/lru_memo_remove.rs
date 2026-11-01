//! `LruMemo::remove`.

use super::lru_memo::LruMemo;

impl<V> LruMemo<V> {
    /// Forgets the answer remembered for `key`, if any.
    pub(super) fn remove(&mut self, key: &str) {
        if let Some((_, stamp)) = self.entries.remove(key) {
            self.order.remove(&stamp);
        }
    }
}
