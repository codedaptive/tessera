//! `StoreContext::known_name`: whether any node has a name, from the context's known-names set.

use super::StoreContext;

impl StoreContext<'_> {
    /// Whether some node has exactly the name `name`, from the set of every distinct node name. The set is read from
    /// the store the first time it is needed and kept for the context's life (when `MemoBounds::nodes_by_name` is
    /// above 0). `None` when the context keeps no set, or when that read fails: its error is kept for `take_error`
    /// and the failure is not remembered, so the next call reads again.
    pub(super) fn known_name(&self, name: &str) -> Option<bool> {
        let mut memo = self.memo.lock().ok()?;
        if !memo.keep_names {
            return None;
        }
        if let Some(names) = &memo.names {
            return Some(names.contains(name));
        }
        let names = match self.read("distinct_node_names", || self.store.distinct_node_names()) {
            Ok(names) => names,
            Err(err) => {
                self.keep(Err::<(), _>(err));
                return None;
            }
        };
        Some(memo.names.insert(names.into_iter().collect()).contains(name))
    }
}
