//! `LruMemo::insert`.

use super::lru_memo::LruMemo;

impl<V> LruMemo<V> {
    /// Remembers `value` for `key` as the most recently used entry, replacing an earlier answer; when that makes the
    /// memo hold more than its capacity, the least recently used entry goes. A capacity of 0 keeps nothing.
    pub(super) fn insert(&mut self, key: &str, value: V) {
        if self.capacity == 0 {
            return;
        }
        self.clock += 1;
        if let Some((_, stamp)) = self.entries.insert(key.to_string(), (value, self.clock)) {
            self.order.remove(&stamp);
        }
        self.order.insert(self.clock, key.to_string());
        while self.entries.len() > self.capacity {
            let Some((_, oldest)) = self.order.pop_first() else {
                break;
            };
            self.entries.remove(&oldest);
        }
    }
}
