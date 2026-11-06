//! `LruMemo::get`.

use super::lru_memo::LruMemo;

impl<V: Clone> LruMemo<V> {
    /// A copy of the answer remembered for `key`, which becomes the most recently used entry; `None` when none is.
    pub(super) fn get(&mut self, key: &str) -> Option<V> {
        self.clock += 1;
        let clock = self.clock;
        let (value, stamp) = self.entries.get_mut(key)?;
        if let Some(name) = self.order.remove(stamp) {
            self.order.insert(clock, name);
        }
        *stamp = clock;
        Some(value.clone())
    }
}
