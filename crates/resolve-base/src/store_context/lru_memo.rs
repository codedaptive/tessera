//! `LruMemo`: a bounded map from a text key to a remembered answer, the least recently used entry evicted first.

use std::collections::{BTreeMap, HashMap};

/// At most `capacity` answers by key (the fork's `LRUCache`): a `get` makes its entry the most recently used, and an
/// `insert` into a full memo evicts the least recently used one. A capacity of 0 remembers nothing.
///
/// Recency is a counter stamped on each use; `order` maps each live stamp to its key, so the oldest entry is the
/// first one in `order` (eviction is O(log n), with no linked list to keep).
#[derive(Debug)]
pub(crate) struct LruMemo<V> {
    pub(super) capacity: usize,
    pub(super) clock: u64,
    pub(super) entries: HashMap<String, (V, u64)>,
    pub(super) order: BTreeMap<u64, String>,
}
